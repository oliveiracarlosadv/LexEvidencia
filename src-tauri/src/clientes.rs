//! Cadastro de clientes. Cada profissional vê os seus; administradores veem todos.
use crate::{
    banco::atividade,
    erro::{Erro, Res},
    nucleo::{Args, Nucleo, Sessao},
    util::*,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

pub fn listar(n: &Nucleo) -> Res<Value> {
    let s = n.exigir()?;
    let c = n.bd();
    let mut st = c.prepare(
        "SELECT c.id,c.nome,c.documento,c.telefone,c.email,c.endereco,c.observacoes,u.nome,
         (SELECT COUNT(*) FROM evidencias e JOIN complementos k ON k.evidencia_id=e.id
          WHERE k.cliente=c.nome AND (?1 OR e.usuario_id=?2) AND e.excluida_em IS NULL)
         FROM clientes c JOIN usuarios u ON u.id=c.usuario_id WHERE ?1 OR c.usuario_id=?2",
    )?;
    let mut l = st
        .query_map(params![s.admin, s.id], |r| {
            Ok(json!({"id": r.get::<_,String>(0)?, "nome": r.get::<_,String>(1)?,
                "documento": documento_formatado(&r.get::<_,String>(2)?), "telefone": r.get::<_,String>(3)?,
                "email": r.get::<_,String>(4)?, "endereco": r.get::<_,String>(5)?, "observacoes": r.get::<_,String>(6)?,
                "responsavel": r.get::<_,String>(7)?, "evidencias": r.get::<_,i64>(8)?}))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    l.sort_by_key(|c| c["nome"].as_str().unwrap_or("").to_lowercase());
    Ok(l.into())
}

/// Dono do cadastro, se a sessão puder acessá-lo.
fn dono(c: &Connection, s: &Sessao, id: &str) -> Res<String> {
    c.query_row(
        "SELECT usuario_id FROM clientes WHERE id=?1 AND (?2 OR usuario_id=?3)",
        params![id, s.admin, s.id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(|| Erro::novo("ausente", "Cliente não encontrado."))
}

pub fn salvar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let nome = a.texto("nome", "nome do cliente")?;
    let documento = match a.opt("documento") {
        Some(d) => cnpj_valido(&d)
            .or_else(|| cpf_valido(&d))
            .ok_or_else(|| Erro::validacao("O CPF ou CNPJ do cliente não é válido."))?,
        None => String::new(),
    };
    let email = a.opt("email").unwrap_or_default();
    if !email.is_empty() && !email_valido(&email) {
        return Err(Erro::validacao("Informe um e-mail válido para o cliente."));
    }
    let (telefone, endereco, obs) = (a.longo("telefone")?, a.longo("endereco")?, a.longo("observacoes")?);
    let mut c = n.bd();
    let t = c.transaction()?;
    let (id, do_usuario, acao) = match a.opt("id") {
        Some(id) => {
            let d = dono(&t, &s, &id)?;
            (id, d, "cliente.atualizado")
        }
        None => (uuid::Uuid::new_v4().to_string(), s.id.clone(), "cliente.cadastrado"),
    };
    // As evidências se ligam ao cliente pelo nome: dois cadastros iguais se confundiriam.
    let outros = t
        .prepare("SELECT nome,documento FROM clientes WHERE usuario_id=?1 AND id<>?2")?
        .query_map([&do_usuario, &id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    if outros.iter().any(|(x, _)| x.to_lowercase() == nome.to_lowercase()) {
        return Err(Erro::validacao("Já existe um cliente com este nome."));
    }
    if !documento.is_empty() && outros.iter().any(|(_, d)| *d == documento) {
        return Err(Erro::validacao("Já existe um cliente com este CPF ou CNPJ."));
    }
    t.execute(
        "INSERT INTO clientes VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?9) ON CONFLICT(id) DO UPDATE SET
         nome=?3,documento=?4,telefone=?5,email=?6,endereco=?7,observacoes=?8,atualizado_em=?9",
        params![id, do_usuario, nome, documento, telefone, email, endereco, obs, agora()],
    )?;
    // O histórico não pode ser apagado: guarda só o identificador, sem dados pessoais.
    atividade(&t, s.autor(), acao, &id, "")?;
    t.commit()?;
    Ok(json!({"id": id, "nome": nome}))
}

/// Apaga o cadastro. As evidências mantêm o nome informado na captura.
pub fn excluir(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let id = Args(v).texto("id", "cliente")?;
    let mut c = n.bd();
    let t = c.transaction()?;
    dono(&t, &s, &id)?;
    t.execute("DELETE FROM clientes WHERE id=?1", [&id])?;
    atividade(&t, s.autor(), "cliente.excluido", &id, "")?;
    t.commit()?;
    Ok(Value::Null)
}
