//! Cadastro do escritório ou instituição, usado na identidade dos relatórios.
use crate::{
    armazenamento,
    banco::{atividade, config, definir_config},
    erro::{Erro, Res},
    nucleo::{Args, Nucleo},
    util::*,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};

pub const COR_PRIMARIA: &str = "#2F4A2B";
pub const COR_SECUNDARIA: &str = "#E0B83C";

fn cor(a: &Args, k: &str, padrao: &str) -> Res<String> {
    let s = a.opt(k).unwrap_or_else(|| padrao.into()).to_uppercase();
    let ok = s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok {
        Ok(s)
    } else {
        Err(Erro::validacao("Cor inválida. Use o formato #RRGGBB."))
    }
}

/// Chave da OAB do escritório em `configuracoes`.
pub const CHAVE_OAB: &str = "escritorio_oab";

pub fn obter(n: &Nucleo) -> Res<Value> {
    let c = n.bd();
    let oab = config(&c, CHAVE_OAB)?.unwrap_or_default();
    Ok(c
        .query_row(
            "SELECT nome,cnpj,endereco,telefone,email,site,cor_primaria,cor_secundaria,logo,logo_formato FROM escritorio",
            [],
            |r| {
                let logo: Option<Vec<u8>> = r.get(8)?;
                let f: Option<String> = r.get(9)?;
                let uri = logo.zip(f).map(|(l, f)| {
                    let m = if f == "svg" { "svg+xml".into() } else { f };
                    format!("data:image/{m};base64,{}", B64.encode(l))
                });
                Ok(json!({"nome": r.get::<_,String>(0)?, "cnpj": documento_formatado(&r.get::<_,String>(1)?),
                    "endereco": r.get::<_,String>(2)?, "telefone": r.get::<_,String>(3)?, "email": r.get::<_,String>(4)?,
                    "site": r.get::<_,String>(5)?, "cor_primaria": r.get::<_,String>(6)?,
                    "cor_secundaria": r.get::<_,String>(7)?, "oab": oab, "logo": uri}))
            },
        )
        .optional()?
        .unwrap_or(Value::Null))
}

pub fn salvar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir_admin()?;
    let a = Args(v);
    let nome = a.texto("nome", "nome do escritório")?;
    let cnpj = match a.opt("cnpj") {
        Some(c) => cnpj_valido(&c)
            .or_else(|| cpf_valido(&c))
            .ok_or_else(|| Erro::validacao("O CNPJ ou CPF informado não é válido."))?,
        None => String::new(),
    };
    let email = a.opt("email").unwrap_or_default();
    if !email.is_empty() && !email_valido(&email) {
        return Err(Erro::validacao("Informe um e-mail válido para o escritório."));
    }
    let (c1, c2) = (cor(&a, "cor_primaria", COR_PRIMARIA)?, cor(&a, "cor_secundaria", COR_SECUNDARIA)?);
    let o = |k| a.opt(k).unwrap_or_default();
    {
        let mut c = n.bd();
        let c = c.transaction()?;
        c.execute(
            "INSERT INTO escritorio(id,nome,cnpj,endereco,telefone,email,site,cor_primaria,cor_secundaria,atualizado_em)
             VALUES(1,?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(id) DO UPDATE SET nome=?1,cnpj=?2,endereco=?3,
             telefone=?4,email=?5,site=?6,cor_primaria=?7,cor_secundaria=?8,atualizado_em=?9",
            params![nome, cnpj, o("endereco"), o("telefone"), email, o("site"), c1, c2, agora()],
        )?;
        definir_config(&c, CHAVE_OAB, &o("oab"))?;
        atividade(&c, s.autor(), "escritorio.atualizado", &nome, "")?;
        c.commit()?;
    }
    obter(n)
}

/// Define ou remove o logotipo. O arquivo também é guardado na pasta PERFIL, sem apagar os anteriores.
pub fn definir_logo(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir_admin()?;
    if obter(n)?.is_null() {
        return Err(Erro::validacao("Salve o nome do escritório antes de enviar o logotipo."));
    }
    let Some(caminho) = Args(v).opt("caminho") else {
        let c = n.bd();
        c.execute("UPDATE escritorio SET logo=NULL,logo_formato=NULL", [])?;
        atividade(&c, s.autor(), "escritorio.logo_removido", "", "")?;
        drop(c);
        return obter(n);
    };
    let bytes = std::fs::read(&caminho)?;
    if bytes.len() > 5 * 1024 * 1024 {
        return Err(Erro::validacao("O logotipo deve ter no máximo 5 MB."));
    }
    let formato = match image::guess_format(&bytes) {
        Ok(image::ImageFormat::Png) => "png",
        Ok(image::ImageFormat::Jpeg) => "jpeg",
        _ if String::from_utf8_lossy(&bytes).contains("<svg") => "svg",
        _ => return Err(Erro::validacao("Use um logotipo em PNG, JPG ou SVG.")),
    };
    if formato != "svg" {
        image::load_from_memory(&bytes)?;
    }
    let raiz = armazenamento::raiz_ativa(&n.bd())?;
    let nome = format!("logotipo-{}.{formato}", chrono::Utc::now().format("%Y%m%d-%H%M%S%3f"));
    gravar_novo(&raiz.exigir()?.join("PERFIL").join(nome), &bytes)?;
    {
        let c = n.bd();
        c.execute("UPDATE escritorio SET logo=?1,logo_formato=?2,atualizado_em=?3", params![bytes, formato, agora()])?;
        atividade(&c, s.autor(), "escritorio.logo_definido", formato, "")?;
    }
    obter(n)
}
