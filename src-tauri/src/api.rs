//! Ponto único de entrada dos comandos da interface. Cada função confere sessão e permissão.
use crate::{
    armazenamento as arm, backup, banco, captura, clientes,
    erro::{Erro, Res},
    escritorio, evidencias as ev, navegador,
    nucleo::{Args, Nucleo},
    relatorio, usuarios,
    util::travar,
};
use serde_json::{json, Value};

/// Únicos comandos aceitos enquanto a pasta dos dados não for encontrada.
const SEM_PASTA: [&str; 6] = ["estado", "localizar_pasta", "recomecar", "abrir_lixeira", "abrir_site", "sair"];

fn estado(n: &Nucleo) -> Res<Value> {
    let sessao = n.sessao_atual().is_some();
    let c = n.bd();
    let raiz = arm::raiz_ativa(&c).ok();
    let total: i64 = c.query_row("SELECT COUNT(*) FROM usuarios", [], |r| r.get(0))?;
    Ok(json!({
        "versao": env!("CARGO_PKG_VERSION"), "sistema": std::env::consts::OS, "tem_usuarios": total > 0, "sessao": sessao,
        "usuarios": usuarios::ativos(&c)?,
        "pasta": raiz.as_ref().map(|r| &r.caminho), "pasta_acessivel": raiz.as_ref().is_some_and(|r| r.exigir().is_ok()),
        "configuracoes": arm::configuracoes(&c)?,
        "pasta_ausente": n.ausente().map(|(caminho, motivo)| json!({"caminho": caminho, "motivo": motivo})),
    }))
}

/// Abre um arquivo registrado ou uma pasta do aplicativo no programa padrão do sistema.
fn abrir(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let alvo = if let Some(id) = a.opt("arquivo") {
        let r = ev::arquivo(n, &id)?;
        if a.logico("pasta") {
            r.caminho.parent().map(|p| p.to_path_buf()).unwrap_or(r.caminho)
        } else if matches!(r.formato.as_str(), "png" | "pdf" | "jpg" | "jpeg" | "txt" | "mhtml") {
            r.caminho
        } else {
            // Documentos de outros formatos podem ser executáveis: mostra só a pasta.
            r.caminho.parent().map(|p| p.to_path_buf()).unwrap_or(r.caminho)
        }
    } else if let Some(id) = a.opt("evidencia") {
        ev::acesso(n, &s, &id)?;
        let c = n.bd();
        let (raiz, pasta): (String, String) =
            c.query_row("SELECT raiz_id,pasta FROM evidencias WHERE id=?1", [&id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        arm::raiz_por_id(&c, &raiz)?.caminho.join(pasta)
    } else {
        let c = n.bd();
        let r = arm::raiz_ativa(&c)?.caminho;
        match a.opt("local").as_deref() {
            Some("principal") => r,
            Some("evidencias") => r.join("EVIDENCIAS"),
            Some("relatorios") => r.join("RELATORIOS"),
            Some("consolidados") => r.join("RELATORIOS/CONSOLIDADOS"),
            Some("backups") => arm::pasta_backup(&c)?,
            _ => return Err(Erro::validacao("Local desconhecido.")),
        }
    };
    if !alvo.exists() {
        return Err(Erro::novo("ausente", "O arquivo ou a pasta não foi encontrado no disco."));
    }
    open::that_detached(&alvo)?;
    Ok(Value::Null)
}

fn abrir_site(v: &Value) -> Res<Value> {
    const SITES: [(&str, &str); 4] = [
        ("repositorio", "https://github.com/oliveiracarlosadv/LexEvidencia"),
        ("licenca", "https://github.com/oliveiracarlosadv/LexEvidencia/blob/main/LICENSE"),
        ("terceiros", "https://github.com/oliveiracarlosadv/LexEvidencia/blob/main/docs/LICENCAS-DE-TERCEIROS.md"),
        ("permissao_tela", "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"),
    ];
    let k = Args(v).texto("site", "site")?;
    let u = SITES.iter().find(|s| s.0 == k).ok_or_else(|| Erro::validacao("Endereço desconhecido."))?.1;
    open::that_detached(u)?;
    Ok(Value::Null)
}

fn abrir_lixeira() -> Res<Value> {
    #[cfg(target_os = "macos")]
    let r = std::env::var("HOME").map(|h| open::that_detached(format!("{h}/.Trash")));
    #[cfg(windows)]
    let r = Ok::<_, std::env::VarError>(
        std::process::Command::new("explorer.exe").arg("shell:RecycleBinFolder").spawn().map(|_| ()),
    );
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = Ok::<_, std::env::VarError>(open::that_detached("trash:///"));
    match r {
        Ok(Ok(())) => Ok(Value::Null),
        _ => Err(Erro::novo("ausente", "Não foi possível abrir a Lixeira. Abra-a pelo sistema.")),
    }
}

pub fn executar(n: &Nucleo, cmd: &str, v: &Value) -> Res<Value> {
    n.conferir_pasta();
    if n.ausente().is_some() && !SEM_PASTA.contains(&cmd) {
        return Err(Erro::novo(
            "pasta_indisponivel",
            "A pasta dos dados não foi encontrada. Conecte o disco e tente de novo.",
        ));
    }
    let a = Args(v);
    match cmd {
        // Disponíveis sem sessão
        "estado" => estado(n),
        "entrar" => usuarios::entrar(n, v),
        "registrar" => usuarios::registrar(n, v),
        "definir_pasta_inicial" => arm::definir_inicial(n, v),
        "localizar_pasta" => arm::localizar(n, v),
        "recomecar" => n.recomecar().map(|_| Value::Null),
        "abrir_lixeira" => abrir_lixeira(),
        "inspecionar_backup" => backup::inspecionar(n, v),
        "restaurar_backup" => backup::restaurar(n, v),
        "sair" => {
            if let Some(s) = n.sessao_atual() {
                banco::atividade(&n.bd(), s.autor(), "sessao.saida", &s.id, "")?;
            }
            n.sair();
            Ok(Value::Null)
        }
        "abrir_site" => abrir_site(v),
        // Perfil e usuários
        "perfil" => usuarios::perfil(n),
        "atualizar_perfil" => usuarios::atualizar_perfil(n, v),
        "usuarios" => usuarios::listar(n),
        "administrar_usuario" => usuarios::administrar(n, v),
        "exportar_meus_dados" => ev::meus_dados(n, v),
        // Escritório
        "escritorio" => n.exigir().and_then(|_| escritorio::obter(n)),
        "salvar_escritorio" => escritorio::salvar(n, v),
        "definir_logo" => escritorio::definir_logo(n, v),
        // Clientes
        "clientes" => clientes::listar(n),
        "salvar_cliente" => clientes::salvar(n, v),
        "excluir_cliente" => clientes::excluir(n, v),
        // Captura
        "fontes" => captura::fontes(n),
        "pedir_permissao" => n.exigir().map(|_| json!({"permissao": captura::permissao(true)})),
        "previa_janela" => captura::previa_janela(n, a.int("janela").unwrap_or(-1)),
        "capturar_tela" => captura::capturar_tela(n, v),
        "capturar_janela" => captura::capturar_janela(n, v),
        "congelar_tela" => captura::congelar(n, v),
        "capturar_area" => captura::capturar_area(n, v),
        "descartar_quadro" => captura::descartar_quadro(n),
        "navegador" => n.exigir().and_then(|_| navegador::estado(n)),
        "abrir_navegador" => navegador::abrir(n, v),
        "fechar_navegador" => n.exigir().and_then(|_| navegador::fechar(n)),
        "capturar_pagina" => navegador::capturar(n, v),
        "parar_captura" => navegador::parar(n),
        // Evidências
        "painel" => ev::painel(n, v),
        "evidencias" => ev::listar(n, v),
        "opcoes_filtro" => ev::opcoes_filtro(n),
        "evidencia" => ev::detalhe(n, &a.texto("id", "evidência")?),
        "complementar" => ev::complementar(n, v),
        "verificar" => ev::verificar(n, &a.texto("id", "evidência")?),
        "verificar_todas" => ev::verificar_todas(n),
        "salvar_anotada" => ev::salvar_anotada(n, v),
        "anexar_documento" => ev::anexar_documento(n, v),
        "excluir" => ev::excluir(n, v),
        "exportar_pacote" => ev::exportar_pacote(n, v),
        "exportar_csv" => ev::exportar_csv(n, v),
        "abrir" => abrir(n, v),
        // Relatórios e histórico
        "gerar_relatorio" => relatorio::gerar(n, v),
        "relatorios" => relatorio::listar(n),
        "pasta_pdf" => relatorio::pasta_pdf(n),
        "atividades" => ev::atividades(n, v),
        "conferir_atividades" => {
            n.exigir_admin()?;
            let (total, falha) = banco::conferir_atividades(&n.bd())?;
            Ok(json!({"total": total, "falha": falha}))
        }
        // Armazenamento e backup
        "armazenamento" => arm::situacao(n),
        "alterar_pasta" => arm::alterar(n, v),
        "definir_pasta_backup" => arm::definir_pasta_backup(n, v),
        "salvar_configuracao" => arm::salvar_configuracao(n, v),
        "backups" => backup::listar(n),
        "executar_backup" => n.exigir_admin().and_then(|_| backup::executar(n, "manual")),
        _ => Err(Erro::novo("comando", format!("Comando desconhecido: {cmd}"))),
    }
}

/// Conteúdo binário para exibição: `arquivo`, `miniatura` ou `quadro`.
pub fn binario(n: &Nucleo, tipo: &str, id: &str) -> Res<Vec<u8>> {
    match tipo {
        "arquivo" => Ok(std::fs::read(ev::arquivo(n, id)?.caminho)?),
        "miniatura" => ev::miniatura(n, id),
        "quadro" => captura::imagem_quadro(n),
        _ => Err(Erro::validacao("Tipo desconhecido.")),
    }
}

/// Backup ao encerrar, quando ativado e quando houve gravação depois do último.
pub fn backup_ao_encerrar_pendente(n: &Nucleo) -> bool {
    let c = n.bd();
    arm::opcao(&c, "backup_ao_encerrar").is_ok_and(|v| v == "sim")
        && c.query_row(
            "SELECT EXISTS(SELECT 1 FROM arquivos WHERE criado_em > IFNULL((SELECT MAX(quando) FROM backups WHERE resultado<>'falha'),''))",
            [], |r| r.get::<_, bool>(0)).unwrap_or(false)
}

pub fn encerrar(n: &Nucleo) {
    let _ = navegador::fechar(n);
    *travar(&n.quadro) = None;
}
