//! Pasta principal escolhida pelo usuário, estrutura LEX_EVIDENCIA, espaço e migração.
use crate::{
    banco::{atividade, config, definir_config},
    erro::{Erro, Res},
    nucleo::{tem_banco, Args, Nucleo, DADOS},
    util::*,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

pub const RAIZ: &str = "LEX_EVIDENCIA";
pub const PASTAS: [&str; 7] =
    ["EVIDENCIAS", "RELATORIOS", "IMAGENS", "DOCUMENTOS", "BACKUPS", "PERFIL", "CONFIGURACOES"];
/// Folga mínima mantida no disco em qualquer gravação.
const FOLGA: u64 = 50 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Raiz {
    pub id: String,
    pub caminho: PathBuf,
}
impl Raiz {
    /// Caminho da raiz, se a pasta estiver acessível.
    pub fn exigir(&self) -> Res<&Path> {
        if self.caminho.join("EVIDENCIAS").is_dir() {
            Ok(&self.caminho)
        } else {
            Err(Erro::novo(
                "pasta_indisponivel",
                format!(
                    "A pasta {} não está acessível. Conecte o disco ou escolha outra pasta em Configurações.",
                    self.caminho.display()
                ),
            ))
        }
    }
}

pub fn raizes(c: &Connection) -> Res<Vec<Raiz>> {
    let mut st = c.prepare("SELECT id,caminho FROM raizes ORDER BY ativa DESC, criada_em")?;
    let l = st
        .query_map([], |r| Ok(Raiz { id: r.get(0)?, caminho: PathBuf::from(r.get::<_, String>(1)?) }))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(l)
}

pub fn raiz_ativa(c: &Connection) -> Res<Raiz> {
    c.query_row("SELECT id,caminho FROM raizes WHERE ativa=1", [], |r| {
        Ok(Raiz { id: r.get(0)?, caminho: PathBuf::from(r.get::<_, String>(1)?) })
    })
    .optional()?
    .ok_or_else(|| Erro::novo("sem_pasta", "Escolha a pasta principal de armazenamento."))
}

pub fn raiz_por_id(c: &Connection, id: &str) -> Res<Raiz> {
    Ok(c.query_row("SELECT id,caminho FROM raizes WHERE id=?1", [id], |r| {
        Ok(Raiz { id: r.get(0)?, caminho: PathBuf::from(r.get::<_, String>(1)?) })
    })?)
}

pub fn testar_escrita(p: &Path) -> Res<()> {
    if !p.is_dir() {
        return Err(Erro::novo(
            "pasta_indisponivel",
            format!("A pasta {} não existe ou não está acessível.", p.display()),
        ));
    }
    let t = p.join(format!(".lex-teste-{}", uuid::Uuid::new_v4()));
    let r = fs::write(&t, b"ok")
        .map_err(|e| Erro::novo("sem_escrita", format!("Não é possível gravar em {}: {e}", p.display())));
    let _ = fs::remove_file(&t);
    r
}

/// Cria (ou reaproveita) a estrutura LEX_EVIDENCIA dentro da pasta escolhida.
pub fn preparar(escolhida: &Path) -> Res<PathBuf> {
    testar_escrita(escolhida)?;
    let base = crate::util::sem_prefixo_longo(&fs::canonicalize(escolhida)?);
    let raiz = if base.file_name().is_some_and(|n| n == RAIZ) { base } else { base.join(RAIZ) };
    for p in PASTAS {
        fs::create_dir_all(raiz.join(p))?;
    }
    testar_escrita(&raiz)?;
    Ok(raiz)
}

pub fn livre(p: &Path) -> Option<u64> {
    fs4::available_space(p).ok()
}

pub fn exigir_espaco(p: &Path, bytes: u64) -> Res<()> {
    match livre(p) {
        Some(l) if l < bytes.saturating_add(FOLGA) => Err(Erro::novo(
            "sem_espaco",
            format!(
                "Espaço insuficiente em {}: são necessários {:.1} MB e há {:.1} MB livres.",
                p.display(),
                (bytes + FOLGA) as f64 / 1048576.0,
                l as f64 / 1048576.0
            ),
        )),
        _ => Ok(()),
    }
}

fn ativar(c: &Connection, caminho: &Path) -> Res<Raiz> {
    let texto = caminho.to_string_lossy().into_owned();
    let id: Option<String> =
        c.query_row("SELECT id FROM raizes WHERE caminho=?1", [&texto], |r| r.get(0)).optional()?;
    let id = id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    c.execute("UPDATE raizes SET ativa=0", [])?;
    c.execute(
        "INSERT INTO raizes VALUES(?1,?2,?3,1) ON CONFLICT(id) DO UPDATE SET ativa=1",
        params![id, texto, agora()],
    )?;
    Ok(Raiz { id, caminho: caminho.to_path_buf() })
}

/// Primeira escolha da pasta, antes de existir qualquer usuário.
pub fn definir_inicial(n: &Nucleo, v: &Value) -> Res<Value> {
    if !n.sem_usuarios()? {
        return Err(Erro::permissao());
    }
    let p = preparar(Path::new(&Args(v).texto("caminho", "pasta")?))?;
    // Pasta de outra instalação ou de uma reinstalação: usa os dados que já estão nela.
    if tem_banco(&p) {
        n.usar_pasta(&p)?;
        return Ok(json!({"caminho": p, "existente": !n.sem_usuarios()?}));
    }
    n.mudar_banco(&p, |c| {
        let t = c.transaction()?;
        ativar(&t, &p)?;
        Ok(t.commit()?)
    })?;
    Ok(json!({"caminho": p, "existente": false}))
}

/// Quando a pasta não é encontrada ao abrir: tenta o mesmo endereço ou o novo lugar indicado.
pub fn localizar(n: &Nucleo, v: &Value) -> Res<Value> {
    let Some((raiz, _)) = n.ausente() else { return Ok(Value::Null) };
    let alvo = match Args(v).opt("caminho") {
        Some(p) => {
            let base = sem_prefixo_longo(&fs::canonicalize(p)?);
            if tem_banco(&base) {
                base
            } else {
                base.join(RAIZ)
            }
        }
        None => raiz,
    };
    n.usar_pasta(&alvo)?;
    Ok(json!({"caminho": alvo}))
}

pub fn pasta_backup(c: &Connection) -> Res<PathBuf> {
    Ok(match config(c, "pasta_backup")? {
        Some(p) => p.into(),
        None => raiz_ativa(c)?.caminho.join("BACKUPS"),
    })
}

fn tamanho_pasta(p: &Path) -> (u64, u64) {
    WalkDir::new(p)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .fold((0, 0), |(t, q), e| (t + e.metadata().map(|m| m.len()).unwrap_or(0), q + 1))
}

pub fn situacao(n: &Nucleo) -> Res<Value> {
    n.exigir()?;
    let (ativa, todas, backup, ultima, limite, ult_backup) = {
        let c = n.bd();
        let ult: Option<(String, String, String)> = c
            .query_row("SELECT quando,resultado,detalhe FROM backups ORDER BY quando DESC LIMIT 1", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?;
        (
            raiz_ativa(&c)?,
            raizes(&c)?,
            pasta_backup(&c)?,
            c.query_row("SELECT MAX(criado_em) FROM arquivos", [], |r| r.get::<_, Option<String>>(0))?,
            config(&c, "alerta_espaco_gb")?.and_then(|v| v.parse::<f64>().ok()).unwrap_or(2.0),
            ult,
        )
    };
    let mut alertas = vec![];
    let acessivel = ativa.exigir().is_ok();
    if !acessivel {
        alertas.push(json!({"nivel": "critico", "texto": format!("A pasta principal {} não está acessível.", ativa.caminho.display())}));
    } else if let Err(e) = testar_escrita(&ativa.caminho) {
        alertas.push(json!({"nivel": "critico", "texto": e.mensagem}));
    }
    let espaco = livre(&ativa.caminho);
    if espaco.is_some_and(|l| (l as f64) < limite * 1073741824.0) {
        alertas.push(json!({"nivel": "aviso", "texto": format!("Pouco espaço livre no disco da pasta principal (menos de {limite} GB).")}));
    }
    if !backup.is_dir() {
        alertas.push(
            json!({"nivel": "aviso", "texto": format!("A pasta de backups {} não está acessível.", backup.display())}),
        );
    }
    if let Some((q, r, d)) = &ult_backup {
        if r != "concluido" {
            alertas.push(json!({"nivel": if r == "falha" {"critico"} else {"aviso"},
                "texto": format!("O último backup ({}) não foi completo: {d}", &q[..10])}));
        }
    }
    let mut antigas = vec![];
    for r in todas.iter().filter(|r| r.id != ativa.id) {
        let usada: i64 = n.bd().query_row("SELECT COUNT(*) FROM arquivos WHERE raiz_id=?1", [&r.id], |x| x.get(0))?;
        if usada > 0 {
            let ok = r.exigir().is_ok();
            if !ok {
                alertas.push(json!({"nivel": "aviso", "texto": format!("A pasta anterior {} não está acessível; {usada} arquivo(s) dependem dela.", r.caminho.display())}));
            }
            antigas.push(json!({"caminho": r.caminho, "arquivos": usada, "acessivel": ok}));
        }
    }
    let (ocupado, quantidade) = tamanho_pasta(&ativa.caminho);
    Ok(json!({
        "principal": ativa.caminho, "acessivel": acessivel,
        "evidencias": ativa.caminho.join("EVIDENCIAS"), "relatorios": ativa.caminho.join("RELATORIOS"),
        "backups": backup, "dados": n.dados(), "ocupado": ocupado, "quantidade": quantidade, "livre": espaco,
        "ultima_gravacao": ultima, "anteriores": antigas, "alertas": alertas
    }))
}

/// Caminho relativo e caminho completo de cada arquivo da raiz, sem temporários.
pub fn listar_arquivos(raiz: &Path, incluir_backups: bool) -> Res<Vec<(String, PathBuf)>> {
    let mut l = vec![];
    let it = WalkDir::new(raiz).sort_by_file_name().into_iter().filter_entry(|e| {
        // O banco em uso é copiado à parte, de forma consistente.
        e.depth() != 1 || (e.file_name() != DADOS && (incluir_backups || e.file_name() != "BACKUPS"))
    });
    for e in it {
        let e = e?;
        let nome = e.file_name().to_string_lossy();
        if e.file_type().is_file()
            && !nome.ends_with(".partial")
            && !nome.starts_with(".lex-teste-")
            && nome != ".DS_Store"
        {
            let rel = e.path().strip_prefix(raiz).map_err(|e| Erro::interno(e.to_string()))?;
            l.push((rel_texto(rel), e.path().to_path_buf()));
        }
    }
    Ok(l)
}

/// Altera a pasta principal. `copiar` leva tudo, conferindo cada hash; `manter` usa a nova só para novos registros.
/// A pasta de origem nunca é apagada.
pub fn alterar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir_admin()?;
    let a = Args(v);
    let modo = a.texto("modo", "modo")?;
    if modo != "copiar" && modo != "manter" {
        return Err(Erro::validacao("Escolha copiar os arquivos ou mantê-los na pasta anterior."));
    }
    let _uso = travar(&n.arquivos_em_uso);
    let (ativa, todas) = {
        let c = n.bd();
        (raiz_ativa(&c)?, raizes(&c)?)
    };
    let escolhida = fs::canonicalize(a.texto("caminho", "pasta")?)?;
    if let Ok(atual) = fs::canonicalize(&ativa.caminho) {
        if escolhida == atual || escolhida.join(RAIZ) == atual {
            return Err(Erro::validacao("Esta já é a pasta principal."));
        }
        if escolhida.starts_with(&atual) {
            return Err(Erro::validacao("A nova pasta não pode ficar dentro da pasta atual."));
        }
    }
    let nova = preparar(&escolhida)?;
    if tem_banco(&nova) {
        return Err(Erro::validacao("Esta pasta já tem dados de outro Lex Evidencia. Escolha outra pasta."));
    }
    let mut copiados = 0u64;
    if modo == "copiar" {
        let mut pendentes: Vec<(PathBuf, PathBuf)> = vec![];
        let mut vistos = std::collections::HashMap::<String, PathBuf>::new();
        let mut bytes = 0;
        for r in &todas {
            if r.caminho == nova {
                continue;
            }
            let em_uso: i64 =
                n.bd().query_row("SELECT COUNT(*) FROM arquivos WHERE raiz_id=?1", [&r.id], |x| x.get(0))?;
            if r.exigir().is_err() && em_uso == 0 && r.id != ativa.id {
                continue;
            }
            for (rel, origem) in listar_arquivos(r.exigir()?, true)? {
                let destino = nova.join(relativo_seguro(&rel)?);
                let rival = vistos.get(&rel).cloned().or(destino.exists().then(|| destino.clone()));
                if let Some(o) = rival {
                    // Arquivos de configuração são gerados de novo; os demais precisam ser idênticos.
                    if rel.starts_with("CONFIGURACOES/") || sha256_arquivo(&o)? == sha256_arquivo(&origem)? {
                        continue;
                    }
                    return Err(Erro::novo(
                        "conflito",
                        format!(
                            "Já existe um arquivo diferente em {}. Nada foi copiado nem substituído.",
                            destino.display()
                        ),
                    ));
                }
                bytes += fs::metadata(&origem)?.len();
                vistos.insert(rel, origem.clone());
                pendentes.push((origem, destino));
            }
        }
        exigir_espaco(&nova, bytes)?;
        for (o, d) in &pendentes {
            copiar_conferindo(o, d)?;
            copiados += 1;
        }
        // Conferência final contra os hashes registrados no banco.
        let c = n.bd();
        let mut st = c.prepare("SELECT caminho,sha256 FROM arquivos WHERE categoria='original'")?;
        let regs = st
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (rel, h) in regs {
            let p = nova.join(relativo_seguro(&rel)?);
            if !p.exists() || sha256_arquivo(&p)?.0 != h {
                return Err(Erro::novo(
                    "conferencia",
                    format!("A cópia de {rel} não confere com o hash registrado. A pasta anterior continua em uso."),
                ));
            }
            somente_leitura(&p, true);
        }
    }
    n.mudar_banco(&nova, |c| {
        let t = c.transaction()?;
        let r = ativar(&t, &nova)?;
        if modo == "copiar" {
            t.execute("UPDATE evidencias SET raiz_id=?1", [&r.id])?;
            t.execute("UPDATE arquivos SET raiz_id=?1", [&r.id])?;
        }
        atividade(
            &t,
            s.autor(),
            "armazenamento.alterado",
            &nova.to_string_lossy(),
            &format!("Anterior: {}. Modo: {modo}. Arquivos copiados: {copiados}.", ativa.caminho.display()),
        )?;
        Ok(t.commit()?)
    })?;
    exportar_configuracoes(n);
    Ok(json!({"caminho": nova, "copiados": copiados, "anterior": ativa.caminho}))
}

pub fn definir_pasta_backup(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir_admin()?;
    let c = n.bd();
    match Args(v).opt("caminho") {
        Some(p) => {
            testar_escrita(Path::new(&p))?;
            definir_config(&c, "pasta_backup", &p)?;
            atividade(&c, s.autor(), "backup.pasta", &p, "")?;
        }
        None => {
            c.execute("DELETE FROM configuracoes WHERE chave='pasta_backup'", [])?;
            atividade(&c, s.autor(), "backup.pasta", "padrão", "")?;
        }
    }
    Ok(Value::Null)
}

/// Opções aceitas, com valor padrão.
const OPCOES: [(&str, &str); 7] = [
    ("consultar_ip", "sim"),
    ("bloqueio_minutos", "15"),
    ("backup_frequencia", "semanal"),
    ("backup_ao_encerrar", "nao"),
    ("alerta_espaco_gb", "2"),
    ("ocultar_janela", "sim"),
    ("tema", "sistema"),
];

pub fn configuracoes(c: &Connection) -> Res<Value> {
    let mut m = serde_json::Map::new();
    for (k, padrao) in OPCOES {
        m.insert(k.into(), config(c, k)?.unwrap_or_else(|| padrao.into()).into());
    }
    Ok(m.into())
}

pub fn opcao(c: &Connection, chave: &str) -> Res<String> {
    let padrao = OPCOES.iter().find(|o| o.0 == chave).map_or("", |o| o.1);
    Ok(config(c, chave)?.unwrap_or_else(|| padrao.into()))
}

pub fn salvar_configuracao(n: &Nucleo, v: &Value) -> Res<Value> {
    let a = Args(v);
    let (k, valor) = (a.texto("chave", "opção")?, a.texto("valor", "valor")?);
    let s = if k == "tema" { n.exigir()? } else { n.exigir_admin()? };
    let simnao = || valor == "sim" || valor == "nao";
    let ok = match k.as_str() {
        "consultar_ip" | "backup_ao_encerrar" | "ocultar_janela" => simnao(),
        "bloqueio_minutos" => valor.parse::<u32>().is_ok_and(|x| x <= 480),
        "backup_frequencia" => ["desativado", "diario", "semanal", "mensal"].contains(&valor.as_str()),
        "alerta_espaco_gb" => valor.parse::<f64>().is_ok_and(|x| (0.0..=1000.0).contains(&x)),
        "tema" => ["sistema", "claro", "escuro"].contains(&valor.as_str()),
        _ => false,
    };
    if !ok {
        return Err(Erro::validacao("Valor de configuração inválido."));
    }
    let r = {
        let c = n.bd();
        definir_config(&c, &k, &valor)?;
        if k != "tema" {
            atividade(&c, s.autor(), "configuracao.alterada", &k, &valor)?;
        }
        configuracoes(&c)?
    };
    exportar_configuracoes(n);
    Ok(r)
}

/// Mantém uma cópia legível das opções em CONFIGURACOES. Não contém dados pessoais nem segredos.
pub fn exportar_configuracoes(n: &Nucleo) {
    let _ = (|| -> Res<()> {
        let c = n.bd();
        let r = raiz_ativa(&c)?;
        let v = json!({"aplicativo": "Lex Evidencia", "versao": env!("CARGO_PKG_VERSION"),
            "atualizado_em": agora(), "opcoes": configuracoes(&c)?, "pasta_backup": pasta_backup(&c)?});
        fs::write(r.exigir()?.join("CONFIGURACOES/configuracoes.json"), serde_json::to_vec_pretty(&v)?)?;
        Ok(())
    })();
}
