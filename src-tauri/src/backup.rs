//! Backup manual e automático, inspeção e restauração.
//!
//! Formato: ZIP com `arquivos/…`, `banco.sqlite` e `manifesto.json` (tamanho e SHA-256 de cada item).
use crate::{
    armazenamento::{self, exigir_espaco, listar_arquivos, livre, opcao, pasta_backup, raiz_ativa, raizes},
    banco::{self, atividade, config, definir_config},
    erro::{Erro, Res},
    nucleo::{Args, Nucleo},
    util::*,
};
use chrono::{DateTime, Duration, Local, Utc};
use rusqlite::params;
use serde_json::{json, Map, Value};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

struct Feito {
    caminho: PathBuf,
    tamanho: u64,
    arquivos: usize,
    avisos: Vec<String>,
}

fn gerar(n: &Nucleo, destino: &Path, tipo: &str) -> Res<Feito> {
    armazenamento::testar_escrita(destino)?;
    let (todas, regs) = {
        let c = n.bd();
        let mut st = c.prepare("SELECT caminho,sha256 FROM arquivos")?;
        let regs = st
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<HashMap<_, _>, _>>()?;
        (raizes(&c)?, regs)
    };
    let mut avisos = vec![];
    let mut itens: HashMap<String, PathBuf> = HashMap::new();
    for r in &todas {
        match r.exigir() {
            Ok(p) => {
                for (rel, cam) in listar_arquivos(p, false)? {
                    // O destino do backup pode estar dentro da pasta principal.
                    if !cam.starts_with(destino) {
                        itens.entry(rel).or_insert(cam);
                    }
                }
            }
            Err(e) => avisos.push(e.mensagem),
        }
    }
    let faltam = regs.keys().filter(|k| !itens.contains_key(*k)).count();
    if faltam > 0 {
        avisos.push(format!("{faltam} arquivo(s) registrado(s) não foram encontrados no disco."));
    }
    let soma: u64 = itens.values().filter_map(|p| fs::metadata(p).ok()).map(|m| m.len()).sum();
    exigir_espaco(destino, soma)?;

    let nome = format!("backup-{}.zip", Local::now().format("%Y%m%d-%H%M%S%3f"));
    let final_ = destino.join(&nome);
    let tmp = destino.join(format!("{nome}.partial"));
    let copia_bd = n.dados().join(format!("copia-{}.sqlite", uuid::Uuid::new_v4()));
    let r = (|| -> Res<Feito> {
        n.bd().execute("VACUUM INTO ?1", [copia_bd.to_string_lossy()])?;
        privado(&copia_bd);
        let mut z = ZipWriter::new(File::create(&tmp)?);
        privado(&tmp);
        let guardar = SimpleFileOptions::default().compression_method(CompressionMethod::Stored).large_file(true);
        let compactar = guardar.compression_method(CompressionMethod::Deflated);
        let mut man = Map::new();
        let mut nomes: Vec<_> = itens.into_iter().collect();
        nomes.sort();
        let quantidade = nomes.len();
        let mut por = |z: &mut ZipWriter<File>, nome: String, p: &Path, op| -> Res<String> {
            let (h, t) = sha256_arquivo(p)?;
            z.start_file(&nome, op)?;
            std::io::copy(&mut File::open(p)?, z)?;
            man.insert(nome, json!({"tamanho": t, "sha256": h}));
            Ok(h)
        };
        for (rel, p) in &nomes {
            let op = if rel.ends_with(".json") || rel.ends_with(".mhtml") { compactar } else { guardar };
            let h = por(&mut z, format!("arquivos/{rel}"), p, op)?;
            if regs.get(rel).is_some_and(|e| *e != h) {
                avisos.push(format!("{rel} não confere com o hash registrado (incluído como está)."));
            }
        }
        por(&mut z, "banco.sqlite".into(), &copia_bd, compactar)?;
        let m = json!({"formato": "lex-evidencia-backup/1", "criado_em": agora(), "tipo": tipo,
            "versao_aplicativo": env!("CARGO_PKG_VERSION"), "versao_banco": banco::VERSAO_ESQUEMA,
            "avisos": avisos, "itens": man});
        z.start_file("manifesto.json", compactar)?;
        z.write_all(&serde_json::to_vec(&m)?)?;
        z.finish()?.sync_all()?;
        // Só vira backup depois de relido e conferido por inteiro.
        conferir(&tmp)?;
        fs::rename(&tmp, &final_)?;
        Ok(Feito {
            tamanho: fs::metadata(&final_)?.len(),
            caminho: final_.clone(),
            arquivos: quantidade,
            avisos: std::mem::take(&mut avisos),
        })
    })();
    let _ = fs::remove_file(&copia_bd);
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

/// Executa e registra o resultado, inclusive quando falha.
pub fn executar(n: &Nucleo, tipo: &str) -> Res<Value> {
    let _uso = travar(&n.arquivos_em_uso);
    let destino = pasta_backup(&n.bd())?;
    let autor = n.sessao_atual();
    let r = gerar(n, &destino, tipo);
    let (resultado, detalhe, tam, qtd, caminho) = match &r {
        Ok(f) if f.avisos.is_empty() => ("concluido", String::new(), f.tamanho, f.arquivos, f.caminho.clone()),
        Ok(f) => ("parcial", f.avisos.join(" "), f.tamanho, f.arquivos, f.caminho.clone()),
        Err(e) => ("falha", e.mensagem.clone(), 0, 0, destino),
    };
    let c = n.bd();
    let quando = agora();
    c.execute(
        "INSERT INTO backups VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            uuid::Uuid::new_v4().to_string(),
            quando,
            tipo,
            caminho.to_string_lossy(),
            tam as i64,
            qtd as i64,
            resultado,
            detalhe
        ],
    )?;
    atividade(
        &c,
        autor.as_ref().and_then(|s| s.autor()),
        &format!("backup.{resultado}"),
        &caminho.to_string_lossy(),
        &detalhe,
    )?;
    r.map(|_| json!({"quando": quando, "destino": caminho, "tamanho": tam, "arquivos": qtd, "resultado": resultado, "detalhe": detalhe}))
}

pub fn listar(n: &Nucleo) -> Res<Value> {
    n.exigir()?;
    let c = n.bd();
    let mut st = c.prepare(
        "SELECT quando,tipo,destino,tamanho,arquivos,resultado,detalhe FROM backups ORDER BY quando DESC LIMIT 50",
    )?;
    let l = st.query_map([], |r| {
        let d: String = r.get(2)?;
        Ok(json!({"quando": r.get::<_,String>(0)?, "tipo": r.get::<_,String>(1)?, "existe": Path::new(&d).is_file(), "destino": d,
            "tamanho": r.get::<_,i64>(3)?, "arquivos": r.get::<_,i64>(4)?, "resultado": r.get::<_,String>(5)?, "detalhe": r.get::<_,String>(6)?}))
    })?.collect::<Result<Vec<_>, _>>()?;
    Ok(l.into())
}

/// Indica se o backup automático venceu. Depois de uma falha, espera uma hora antes de repetir.
pub fn vencido(n: &Nucleo, agora: DateTime<Utc>) -> Res<bool> {
    let c = n.bd();
    if raiz_ativa(&c).is_err() {
        return Ok(false);
    }
    let dias = match opcao(&c, "backup_frequencia")?.as_str() {
        "diario" => 1,
        "semanal" => 7,
        "mensal" => 30,
        _ => return Ok(false),
    };
    let ha: i64 = c.query_row("SELECT COUNT(*) FROM arquivos", [], |r| r.get(0))?;
    if ha == 0 {
        return Ok(false);
    }
    let ult = |w: &str| -> Res<Option<DateTime<Utc>>> {
        let t: Option<String> = c.query_row(&format!("SELECT MAX(quando) FROM backups WHERE {w}"), [], |r| r.get(0))?;
        Ok(t.and_then(|t| DateTime::parse_from_rfc3339(&t).ok()).map(|d| d.with_timezone(&Utc)))
    };
    if ult("resultado='falha'")?.is_some_and(|t| agora - t < Duration::hours(1)) {
        return Ok(false);
    }
    Ok(ult("resultado<>'falha'")?.is_none_or(|t| agora - t >= Duration::days(dias)))
}

/// Relê o ZIP inteiro e confere cada item com o manifesto.
fn conferir(p: &Path) -> Res<Value> {
    let mut z = ZipArchive::new(File::open(p)?)
        .map_err(|_| Erro::novo("backup_invalido", "O arquivo não é um backup válido ou está danificado."))?;
    let man: Value = {
        let f = z
            .by_name("manifesto.json")
            .map_err(|_| Erro::novo("backup_invalido", "O arquivo não é um backup do Lex Evidencia."))?;
        let mut t = String::new();
        f.take(256 << 20).read_to_string(&mut t)?;
        serde_json::from_str(&t)?
    };
    if man["formato"] != "lex-evidencia-backup/1" {
        return Err(Erro::novo("backup_invalido", "Formato de backup não reconhecido."));
    }
    if man["versao_banco"].as_i64().unwrap_or(i64::MAX) > banco::VERSAO_ESQUEMA {
        return Err(Erro::novo("versao", "O backup foi criado por uma versão mais nova do aplicativo."));
    }
    let itens = man["itens"].as_object().ok_or_else(|| Erro::novo("backup_invalido", "Manifesto incompleto."))?;
    if z.len() != itens.len() + 1 || !itens.contains_key("banco.sqlite") {
        return Err(Erro::novo("backup_invalido", "O conteúdo do backup não corresponde ao manifesto."));
    }
    for (nome, i) in itens {
        relativo_seguro(nome)?;
        let mut f =
            z.by_name(nome).map_err(|_| Erro::novo("backup_invalido", format!("Falta o arquivo {nome} no backup.")))?;
        let (h, t) = sha256_leitor(&mut f)
            .map_err(|_| Erro::novo("backup_invalido", format!("O arquivo {nome} está danificado no backup.")))?;
        if i["sha256"] != h.as_str() || i["tamanho"].as_u64() != Some(t) {
            return Err(Erro::novo("backup_invalido", format!("O arquivo {nome} não confere com o hash do backup.")));
        }
    }
    Ok(man)
}

fn autorizar(n: &Nucleo) -> Res<()> {
    // Em uma instalação nova, sem usuários, a restauração é permitida para recuperar os dados.
    if !n.sem_usuarios()? {
        n.exigir_admin()?;
    }
    Ok(())
}

fn comparar(man: &Value, raiz: &Path) -> Res<(Vec<String>, Vec<String>, u64)> {
    let (mut novos, mut conflitos, mut iguais) = (vec![], vec![], 0);
    for (nome, i) in man["itens"].as_object().into_iter().flatten() {
        let Some(rel) = nome.strip_prefix("arquivos/") else { continue };
        let p = raiz.join(relativo_seguro(rel)?);
        if !p.exists() {
            novos.push(rel.to_string());
        } else if sha256_arquivo(&p)?.0 == i["sha256"].as_str().unwrap_or("") {
            iguais += 1;
        } else {
            conflitos.push(rel.to_string());
        }
    }
    Ok((novos, conflitos, iguais))
}

fn extrair_banco(n: &Nucleo, p: &Path) -> Res<PathBuf> {
    let mut z = ZipArchive::new(File::open(p)?)?;
    let alvo = n.dados().join(format!("restaurar-{}.sqlite", uuid::Uuid::new_v4()));
    let mut f = File::create(&alvo)?;
    std::io::copy(&mut z.by_name("banco.sqlite")?, &mut f)?;
    f.sync_all()?;
    privado(&alvo);
    Ok(alvo)
}

fn apagar_banco(p: &Path) {
    for ext in ["", "-wal", "-shm"] {
        let mut x = p.as_os_str().to_owned();
        x.push(ext);
        let _ = fs::remove_file(x);
    }
}

/// Confere a integridade do backup e informa o que seria restaurado. Não altera nada.
pub fn inspecionar(n: &Nucleo, v: &Value) -> Res<Value> {
    autorizar(n)?;
    let p = PathBuf::from(Args(v).texto("caminho", "backup")?);
    let man = conferir(&p)?;
    let raiz = raiz_ativa(&n.bd())?;
    let (novos, conflitos, iguais) = comparar(&man, raiz.exigir()?)?;
    let bd = extrair_banco(n, &p)?;
    let dados = (|| -> Res<Value> {
        let c = banco::abrir(&bd)?;
        let q = |t: &str| -> Res<i64> { Ok(c.query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| r.get(0))?) };
        let esc: Option<String> = c.query_row("SELECT nome FROM escritorio", [], |r| r.get(0)).ok();
        Ok(
            json!({"evidencias": q("evidencias")?, "usuarios": q("usuarios")?, "atividades": q("atividades")?, "escritorio": esc}),
        )
    })();
    apagar_banco(&bd);
    let lim = |l: &[String]| l.iter().take(200).cloned().collect::<Vec<_>>();
    Ok(json!({"criado_em": man["criado_em"], "versao": man["versao_aplicativo"], "avisos": man["avisos"],
        "tamanho": fs::metadata(&p)?.len(), "novos": novos.len(), "iguais": iguais, "conflitos": conflitos.len(),
        "lista_novos": lim(&novos), "lista_conflitos": lim(&conflitos), "dados": dados?}))
}

/// Restaura arquivos e banco. Arquivos existentes e diferentes só são trocados com confirmação
/// e, mesmo assim, a versão atual é renomeada e preservada ao lado.
pub fn restaurar(n: &Nucleo, v: &Value) -> Res<Value> {
    autorizar(n)?;
    let a = Args(v);
    if !a.logico("confirmado") {
        return Err(Erro::validacao("Confirme a restauração."));
    }
    let substituir = a.logico("substituir_conflitos");
    let p = PathBuf::from(a.texto("caminho", "backup")?);
    let _uso = travar(&n.arquivos_em_uso);
    let man = conferir(&p)?;
    let (raiz, pasta_bk, caminho_bk) = {
        let c = n.bd();
        (raiz_ativa(&c)?, config(&c, "pasta_backup")?, pasta_backup(&c)?)
    };
    let base = raiz.exigir()?.to_path_buf();
    let (novos, conflitos, _) = comparar(&man, &base)?;
    let total: u64 =
        novos.iter().chain(&conflitos).filter_map(|r| man["itens"][format!("arquivos/{r}")]["tamanho"].as_u64()).sum();
    exigir_espaco(&base, total)?;
    // Com registros existentes, um backup do estado atual é obrigatório antes de qualquer troca.
    let mut previo = Value::Null;
    if !n.sem_usuarios()? {
        let f = gerar(n, &caminho_bk, "antes da restauração")?;
        previo = json!(f.caminho);
    }
    let carimbo = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let mut z = ZipArchive::new(File::open(&p)?)?;
    let mut restaurados = 0;
    let trocar: &[String] = if substituir { &conflitos } else { &[] };
    for rel in novos.iter().chain(trocar) {
        let d = base.join(relativo_seguro(rel)?);
        if let Some(pai) = d.parent() {
            fs::create_dir_all(pai)?;
        }
        let nome = d.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
        let tmp = d.with_file_name(format!(".{nome}.partial"));
        let mut f = File::create(&tmp)?;
        std::io::copy(&mut z.by_name(&format!("arquivos/{rel}"))?, &mut f)?;
        f.sync_all()?;
        drop(f);
        if man["itens"][format!("arquivos/{rel}")]["sha256"] != sha256_arquivo(&tmp)?.0.as_str() {
            let _ = fs::remove_file(&tmp);
            return Err(Erro::novo("restauracao", format!("{rel} não confere após a gravação. A restauração foi interrompida; o banco atual não foi alterado.")));
        }
        if d.exists() {
            fs::rename(&d, d.with_file_name(format!("{nome}.antes-da-restauracao-{carimbo}")))?;
        }
        fs::rename(&tmp, &d)?;
        if rel.starts_with("EVIDENCIAS/") {
            somente_leitura(&d, true);
        }
        restaurados += 1;
    }
    let novo = extrair_banco(n, &p)?;
    let r = (|| -> Res<()> {
        {
            // O banco restaurado passa a apontar para a pasta em uso neste computador.
            let mut c = banco::abrir(&novo)?;
            let ok: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
            if ok != "ok" {
                return Err(Erro::novo("backup_invalido", "O banco de dados do backup está danificado."));
            }
            let t = c.transaction()?;
            t.execute("UPDATE raizes SET ativa=0", [])?;
            let outro: Option<String> = t
                .query_row("SELECT id FROM raizes WHERE caminho=?1", [raiz.caminho.to_string_lossy()], |r| r.get(0))
                .ok();
            let id = outro.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            t.execute(
                "INSERT INTO raizes VALUES(?1,?2,?3,1) ON CONFLICT(id) DO UPDATE SET ativa=1",
                params![id, raiz.caminho.to_string_lossy(), agora()],
            )?;
            t.execute("UPDATE evidencias SET raiz_id=?1", [&id])?;
            t.execute("UPDATE arquivos SET raiz_id=?1", [&id])?;
            t.execute("DELETE FROM raizes WHERE id<>?1", [&id])?;
            match &pasta_bk {
                Some(x) => definir_config(&t, "pasta_backup", x)?,
                None => {
                    t.execute("DELETE FROM configuracoes WHERE chave='pasta_backup'", [])?;
                }
            }
            atividade(
                &t,
                None,
                "backup.restaurado",
                &p.to_string_lossy(),
                &format!(
                    "{restaurados} arquivo(s) restaurado(s); {} conflito(s) {}.",
                    conflitos.len(),
                    if substituir { "substituídos com cópia" } else { "mantidos" }
                ),
            )?;
            t.commit()?;
            c.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        }
        n.substituir_banco(&novo, &n.dados().join(format!("banco-antes-da-restauracao-{carimbo}.sqlite")))
    })();
    apagar_banco(&novo);
    r?;
    n.sair();
    armazenamento::exportar_configuracoes(n);
    Ok(json!({"restaurados": restaurados, "conflitos": conflitos.len(), "substituidos": substituir,
        "backup_previo": previo, "livre": livre(&base)}))
}
