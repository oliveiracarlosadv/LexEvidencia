//! Cadastro e perfis profissionais. O aplicativo não usa senha: quem abre o computador abre os dados.
use crate::{
    banco::atividade,
    erro::{Erro, Res},
    nucleo::{Args, Nucleo, Sessao},
    util::*,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

const UFS: &str = "AC AL AP AM BA CE DF ES GO MA MT MS MG PA PB PR PE PI RJ RN RS RO RR SC SP SE TO";

struct Dados {
    nome: String,
    profissao: String,
    registro: String,
    orgao: String,
    uf: String,
    email: String,
    telefone: String,
}

fn dados(a: &Args) -> Res<Dados> {
    let d = Dados {
        nome: a.texto("nome", "nome completo")?,
        profissao: a.texto("profissao", "profissão")?,
        registro: a.texto("registro", "número de registro profissional")?,
        orgao: a.texto("orgao", "órgão de registro")?,
        uf: a.texto("uf", "estado do registro")?.to_uppercase(),
        email: a.texto("email", "e-mail")?.to_lowercase(),
        telefone: a.texto("telefone", "telefone")?,
    };
    if d.nome.split_whitespace().count() < 2 {
        return Err(Erro::validacao("Informe o nome completo."));
    }
    if !UFS.split(' ').any(|u| u == d.uf) {
        return Err(Erro::validacao("Selecione o estado do registro."));
    }
    if !email_valido(&d.email) {
        return Err(Erro::validacao("Informe um e-mail válido."));
    }
    if !(10..=13).contains(&digitos(&d.telefone).len()) {
        return Err(Erro::validacao("Informe o telefone com DDD."));
    }
    Ok(d)
}

fn email_livre(n: &Nucleo, email: &str, exceto: &str) -> Res<()> {
    let existe: bool =
        n.bd().query_row("SELECT EXISTS(SELECT 1 FROM usuarios WHERE email=?1 AND id<>?2)", [email, exceto], |r| {
            r.get(0)
        })?;
    if existe {
        return Err(Erro::validacao("Já existe um usuário com este e-mail."));
    }
    Ok(())
}

fn gravar_contato(c: &Connection, id: &str, cpf: &str, telefone: &str) -> Res<()> {
    c.execute(
        "INSERT INTO usuarios_contato VALUES(?1,?2,?3)
         ON CONFLICT(usuario_id) DO UPDATE SET cpf=?2, telefone=?3",
        [id, cpf, telefone],
    )?;
    Ok(())
}

/// Cria um usuário. O primeiro é administrador; os demais são criados por um administrador.
pub fn registrar(n: &Nucleo, v: &Value) -> Res<Value> {
    let primeiro = n.sem_usuarios()?;
    let autor = if primeiro { None } else { Some(n.exigir_admin()?) };
    if primeiro {
        crate::armazenamento::raiz_ativa(&n.bd())?;
    }
    let a = Args(v);
    let d = dados(&a)?;
    let cpf = cpf_valido(&a.texto("cpf", "CPF")?).ok_or_else(|| Erro::validacao("O CPF informado não é válido."))?;
    email_livre(n, &d.email, "")?;
    let papel =
        if primeiro || a.opt("papel").as_deref() == Some("administrador") { "administrador" } else { "profissional" };
    let id = uuid::Uuid::new_v4().to_string();
    let c = n.bd();
    c.execute(
        "INSERT INTO usuarios(id,nome,profissao,registro,orgao,uf,email,papel,cpf_mascarado,
         senha_hash,senha_sal,chave_senha,recuperacao_sal,chave_recuperacao,criado_em)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,'','','','','',?10)",
        params![id, d.nome, d.profissao, d.registro, d.orgao, d.uf, d.email, papel, cpf_mascarado(&cpf), agora()],
    )?;
    gravar_contato(&c, &id, &cpf, &d.telefone)?;
    let quem = autor.as_ref().map_or(Some((id.as_str(), d.nome.as_str())), |s| s.autor());
    atividade(&c, quem, "usuario.criado", &id, &format!("{} ({papel})", d.nome))?;
    drop(c);
    if primeiro {
        n.entrar(Sessao { id: id.clone(), nome: d.nome, admin: true });
    }
    Ok(json!({"id": id}))
}

/// Usuários ativos, para escolher quem está usando o aplicativo.
pub fn ativos(c: &Connection) -> Res<Vec<Value>> {
    let mut st = c.prepare("SELECT id,nome,orgao,registro,uf FROM usuarios WHERE ativo=1 ORDER BY nome")?;
    let l = st.query_map([], |r| {
        Ok(json!({"id": r.get::<_,String>(0)?, "nome": r.get::<_,String>(1)?, "orgao": r.get::<_,String>(2)?,
            "registro": r.get::<_,String>(3)?, "uf": r.get::<_,String>(4)?}))
    })?;
    Ok(l.collect::<Result<_, _>>()?)
}

/// Abre o aplicativo em nome de um usuário. Sem `id`, só quando há um único usuário ativo.
pub fn entrar(n: &Nucleo, v: &Value) -> Res<Value> {
    let id = match Args(v).opt("id") {
        Some(id) => id,
        None => match ativos(&n.bd())?.as_slice() {
            [u] => u["id"].as_str().unwrap_or("").to_string(),
            _ => return Err(Erro::validacao("Escolha quem está usando o aplicativo.")),
        },
    };
    let (nome, papel): (String, String) = n
        .bd()
        .query_row("SELECT nome,papel FROM usuarios WHERE id=?1 AND ativo=1", [&id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?
        .ok_or_else(|| Erro::novo("inativo", "Este usuário não existe ou está desativado."))?;
    atividade(&n.bd(), Some((&id, &nome)), "sessao.entrada", &id, "")?;
    n.entrar(Sessao { id, nome, admin: papel == "administrador" });
    perfil(n)
}

pub fn perfil(n: &Nucleo) -> Res<Value> {
    let s = n.sessao_atual().ok_or_else(|| Erro::novo("sessao", "Escolha quem está usando o aplicativo."))?;
    let c = n.bd();
    // Sem contato: cadastro da versão com senha, cujo CPF e telefone só a senha decifrava.
    Ok(c.query_row(
        "SELECT nome,profissao,registro,orgao,uf,email,papel,cpf_mascarado,criado_em,k.cpf,k.telefone
         FROM usuarios u LEFT JOIN usuarios_contato k ON k.usuario_id=u.id WHERE u.id=?1",
        [&s.id],
        |r| {
            Ok(json!({"id": s.id, "nome": r.get::<_,String>(0)?, "profissao": r.get::<_,String>(1)?,
                    "registro": r.get::<_,String>(2)?, "orgao": r.get::<_,String>(3)?, "uf": r.get::<_,String>(4)?,
                    "email": r.get::<_,String>(5)?, "papel": r.get::<_,String>(6)?, "cpf_mascarado": r.get::<_,String>(7)?,
                    "criado_em": r.get::<_,String>(8)?, "cpf": r.get::<_,Option<String>>(9)?,
                    "telefone": r.get::<_,Option<String>>(10)?}))
        },
    )?)
}

pub fn atualizar_perfil(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let d = dados(&a)?;
    let cpf = cpf_valido(&a.texto("cpf", "CPF")?).ok_or_else(|| Erro::validacao("O CPF informado não é válido."))?;
    email_livre(n, &d.email, &s.id)?;
    {
        let c = n.bd();
        c.execute(
            // O que restou da versão com senha deixa de ter uso e é apagado.
            "UPDATE usuarios SET nome=?1,profissao=?2,registro=?3,orgao=?4,uf=?5,email=?6,cpf_mascarado=?7,
             cpf_cifrado=NULL,telefone_cifrado=NULL,senha_hash='',senha_sal='',chave_senha='',
             recuperacao_sal='',chave_recuperacao='',senha_provisoria=0 WHERE id=?8",
            params![d.nome, d.profissao, d.registro, d.orgao, d.uf, d.email, cpf_mascarado(&cpf), s.id],
        )?;
        gravar_contato(&c, &s.id, &cpf, &d.telefone)?;
        atividade(&c, s.autor(), "perfil.atualizado", &s.id, "")?;
    }
    n.entrar(Sessao { nome: d.nome, ..s });
    perfil(n)
}

pub fn listar(n: &Nucleo) -> Res<Value> {
    n.exigir_admin()?;
    let c = n.bd();
    let mut st = c.prepare(
        "SELECT id,nome,profissao,registro,orgao,uf,email,papel,ativo,criado_em,
         (SELECT COUNT(*) FROM evidencias e WHERE e.usuario_id=u.id AND excluida_em IS NULL) FROM usuarios u ORDER BY nome",
    )?;
    let l = st
        .query_map([], |r| {
            Ok(json!({"id": r.get::<_,String>(0)?, "nome": r.get::<_,String>(1)?, "profissao": r.get::<_,String>(2)?,
                "registro": r.get::<_,String>(3)?, "orgao": r.get::<_,String>(4)?, "uf": r.get::<_,String>(5)?,
                "email": r.get::<_,String>(6)?, "papel": r.get::<_,String>(7)?, "ativo": r.get::<_,bool>(8)?,
                "criado_em": r.get::<_,String>(9)?, "evidencias": r.get::<_,i64>(10)?}))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(l.into())
}

/// Ações do administrador sobre outros usuários: ativar, desativar e mudar papel.
pub fn administrar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir_admin()?;
    let a = Args(v);
    let id = a.texto("id", "usuário")?;
    let acao = a.texto("acao", "ação")?;
    if id == s.id {
        return Err(Erro::validacao("Use a aba Perfil para alterar a sua própria conta."));
    }
    let nome: String = n.bd().query_row("SELECT nome FROM usuarios WHERE id=?1", [&id], |r| r.get(0))?;
    match acao.as_str() {
        "ativar" | "desativar" => {
            n.bd().execute("UPDATE usuarios SET ativo=?1 WHERE id=?2", params![acao == "ativar", id])?;
        }
        "administrador" | "profissional" => {
            n.bd().execute("UPDATE usuarios SET papel=?1 WHERE id=?2", [&acao, &id])?;
        }
        _ => return Err(Erro::validacao("Ação desconhecida.")),
    }
    atividade(&n.bd(), s.autor(), &format!("usuario.{acao}"), &id, &nome)?;
    Ok(Value::Null)
}
