//! Cadastro, autenticação e perfis profissionais.
use crate::{
    banco::atividade,
    erro::{Erro, Res},
    nucleo::{Args, Nucleo, Sessao},
    seguranca::*,
    util::*,
};
use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, OptionalExtension};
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
    let senha = a.bruto("senha");
    validar_senha(&senha)?;
    email_livre(n, &d.email, "")?;
    let papel =
        if primeiro || a.opt("papel").as_deref() == Some("administrador") { "administrador" } else { "profissional" };
    let id = uuid::Uuid::new_v4().to_string();
    let chave = nova_chave()?;
    let codigo = codigo_recuperacao()?;
    let (s1, s2) = (novo_sal()?, novo_sal()?);
    let k_senha = cifrar(&derivar(&senha, &s1)?, &chave[..])?;
    let k_rec = cifrar(&derivar(&normalizar_codigo(&codigo), &s2)?, &chave[..])?;
    let c = n.bd();
    c.execute(
        "INSERT INTO usuarios(id,nome,profissao,registro,orgao,uf,email,papel,cpf_mascarado,cpf_cifrado,
         telefone_cifrado,senha_hash,senha_sal,chave_senha,recuperacao_sal,chave_recuperacao,senha_provisoria,criado_em)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)",
        params![
            id,
            d.nome,
            d.profissao,
            d.registro,
            d.orgao,
            d.uf,
            d.email,
            papel,
            cpf_mascarado(&cpf),
            cifrar(&chave, cpf.as_bytes())?,
            cifrar(&chave, d.telefone.as_bytes())?,
            hash_senha(&senha)?,
            s1,
            k_senha,
            s2,
            k_rec,
            !primeiro,
            agora()
        ],
    )?;
    let quem = autor.as_ref().map_or(Some((id.as_str(), d.nome.as_str())), |s| s.autor());
    atividade(&c, quem, "usuario.criado", &id, &format!("{} ({papel})", d.nome))?;
    drop(c);
    if primeiro {
        n.entrar(Sessao { id: id.clone(), nome: d.nome, admin: true, chave });
    }
    Ok(json!({"id": id, "codigo_recuperacao": codigo}))
}

pub fn autenticar(n: &Nucleo, v: &Value) -> Res<Value> {
    let a = Args(v);
    let email = a.texto("email", "e-mail")?.to_lowercase();
    let senha = a.bruto("senha");
    let generico = || Erro::novo("credenciais", "E-mail ou senha incorretos.");
    type L = (String, String, String, bool, String, String, String, i64, Option<String>);
    let linha: Option<L> = n
        .bd()
        .query_row(
            "SELECT id,nome,papel,ativo,senha_hash,senha_sal,chave_senha,falhas,bloqueado_ate FROM usuarios WHERE email=?1",
            [&email],
            |r| {
                Ok((
                    r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
                    r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?,
                ))
            },
        )
        .optional()?;
    let Some((id, nome, papel, ativo, hash, sal, ck, falhas, bloq)) = linha else {
        // Custo equivalente ao de uma conta existente, para não revelar quais e-mails existem.
        let _ = hash_senha(&senha)?;
        return Err(generico());
    };
    if let Some(t) = bloq.and_then(|b| DateTime::parse_from_rfc3339(&b).ok()) {
        let falta = t.with_timezone(&Utc) - Utc::now();
        if falta > Duration::zero() {
            return Err(Erro::novo(
                "bloqueado",
                format!("Muitas tentativas. Aguarde {} minuto(s) e tente de novo.", falta.num_minutes() + 1),
            ));
        }
    }
    if !confere_senha(&senha, &hash) {
        let f = falhas + 1;
        let ate = (f >= 5).then(|| iso(Utc::now() + Duration::minutes((1 << (f - 5).min(6)).min(60))));
        let c = n.bd();
        c.execute("UPDATE usuarios SET falhas=?1, bloqueado_ate=?2 WHERE id=?3", params![f, ate, id])?;
        atividade(&c, Some((&id, &nome)), "sessao.falha", &id, &format!("Tentativa {f}"))?;
        return Err(generico());
    }
    if !ativo {
        return Err(Erro::novo("inativo", "Este usuário está desativado. Procure o administrador."));
    }
    let chave = decifrar_chave(&derivar(&senha, &sal)?, &ck)?;
    {
        let c = n.bd();
        c.execute("UPDATE usuarios SET falhas=0, bloqueado_ate=NULL WHERE id=?1", [&id])?;
        atividade(&c, Some((&id, &nome)), "sessao.entrada", &id, "")?;
    }
    n.entrar(Sessao { id, nome, admin: papel == "administrador", chave });
    perfil(n)
}

pub fn perfil(n: &Nucleo) -> Res<Value> {
    let s = n.sessao_atual().ok_or_else(|| Erro::novo("sessao", "Sessão encerrada. Entre novamente."))?;
    let c = n.bd();
    let (mut v, cpf, tel): (Value, Option<String>, Option<String>) = c.query_row(
        "SELECT nome,profissao,registro,orgao,uf,email,papel,cpf_mascarado,senha_provisoria,criado_em,cpf_cifrado,telefone_cifrado
         FROM usuarios WHERE id=?1",
        [&s.id],
        |r| {
            Ok((
                json!({"id": s.id, "nome": r.get::<_,String>(0)?, "profissao": r.get::<_,String>(1)?,
                    "registro": r.get::<_,String>(2)?, "orgao": r.get::<_,String>(3)?, "uf": r.get::<_,String>(4)?,
                    "email": r.get::<_,String>(5)?, "papel": r.get::<_,String>(6)?, "cpf_mascarado": r.get::<_,String>(7)?,
                    "senha_provisoria": r.get::<_,bool>(8)?, "criado_em": r.get::<_,String>(9)?}),
                r.get(10)?,
                r.get(11)?,
            ))
        },
    )?;
    let abrir = |t: Option<String>| -> Value {
        t.and_then(|t| decifrar(&s.chave, &t).ok())
            .map(|b| String::from_utf8_lossy(&b).into_owned().into())
            .unwrap_or(Value::Null)
    };
    v["cpf"] = abrir(cpf);
    v["telefone"] = abrir(tel);
    Ok(v)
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
            "UPDATE usuarios SET nome=?1,profissao=?2,registro=?3,orgao=?4,uf=?5,email=?6,cpf_mascarado=?7,
             cpf_cifrado=?8,telefone_cifrado=?9 WHERE id=?10",
            params![
                d.nome,
                d.profissao,
                d.registro,
                d.orgao,
                d.uf,
                d.email,
                cpf_mascarado(&cpf),
                cifrar(&s.chave, cpf.as_bytes())?,
                cifrar(&s.chave, d.telefone.as_bytes())?,
                s.id
            ],
        )?;
        atividade(&c, s.autor(), "perfil.atualizado", &s.id, "")?;
    }
    n.entrar(Sessao { nome: d.nome, ..s });
    perfil(n)
}

fn gravar_senha(n: &Nucleo, id: &str, senha: &str, chave: &Chave, provisoria: bool) -> Res<()> {
    let sal = novo_sal()?;
    n.bd().execute(
        "UPDATE usuarios SET senha_hash=?1,senha_sal=?2,chave_senha=?3,senha_provisoria=?4,falhas=0,bloqueado_ate=NULL WHERE id=?5",
        params![hash_senha(senha)?, sal, cifrar(&derivar(senha, &sal)?, &chave[..])?, provisoria, id],
    )?;
    Ok(())
}

fn gravar_codigo(n: &Nucleo, id: &str, chave: &Chave) -> Res<String> {
    let (codigo, sal) = (codigo_recuperacao()?, novo_sal()?);
    n.bd().execute(
        "UPDATE usuarios SET recuperacao_sal=?1,chave_recuperacao=?2 WHERE id=?3",
        params![sal, cifrar(&derivar(&normalizar_codigo(&codigo), &sal)?, &chave[..])?, id],
    )?;
    Ok(codigo)
}

fn conferir_senha_atual(n: &Nucleo, id: &str, senha: &str) -> Res<()> {
    let h: String = n.bd().query_row("SELECT senha_hash FROM usuarios WHERE id=?1", [id], |r| r.get(0))?;
    if confere_senha(senha, &h) {
        Ok(())
    } else {
        Err(Erro::novo("credenciais", "A senha atual não confere."))
    }
}

pub fn alterar_senha(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    conferir_senha_atual(n, &s.id, &a.bruto("atual"))?;
    let nova = a.bruto("nova");
    validar_senha(&nova)?;
    gravar_senha(n, &s.id, &nova, &s.chave, false)?;
    atividade(&n.bd(), s.autor(), "senha.alterada", &s.id, "")?;
    Ok(Value::Null)
}

pub fn novo_codigo(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    conferir_senha_atual(n, &s.id, &Args(v).bruto("atual"))?;
    let codigo = gravar_codigo(n, &s.id, &s.chave)?;
    atividade(&n.bd(), s.autor(), "recuperacao.renovada", &s.id, "")?;
    Ok(json!({"codigo_recuperacao": codigo}))
}

/// Redefine a senha com o código de recuperação e emite um novo código.
pub fn recuperar(n: &Nucleo, v: &Value) -> Res<Value> {
    let a = Args(v);
    let email = a.texto("email", "e-mail")?.to_lowercase();
    let codigo = normalizar_codigo(&a.texto("codigo", "código de recuperação")?);
    let nova = a.bruto("nova");
    validar_senha(&nova)?;
    let falha = || Erro::novo("credenciais", "E-mail ou código de recuperação incorretos.");
    let (id, nome, sal, ck): (String, String, String, String) = n
        .bd()
        .query_row(
            "SELECT id,nome,recuperacao_sal,chave_recuperacao FROM usuarios WHERE email=?1 AND ativo=1",
            [&email],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .ok_or_else(falha)?;
    let chave = decifrar_chave(&derivar(&codigo, &sal)?, &ck).map_err(|_| falha())?;
    gravar_senha(n, &id, &nova, &chave, false)?;
    let codigo = gravar_codigo(n, &id, &chave)?;
    atividade(&n.bd(), Some((&id, &nome)), "senha.recuperada", &id, "")?;
    Ok(json!({"codigo_recuperacao": codigo}))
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

/// Ações do administrador sobre outros usuários: ativar, desativar, mudar papel e redefinir senha.
pub fn administrar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir_admin()?;
    let a = Args(v);
    let id = a.texto("id", "usuário")?;
    let acao = a.texto("acao", "ação")?;
    if id == s.id {
        return Err(Erro::validacao("Use a aba Perfil para alterar a sua própria conta."));
    }
    let nome: String = n.bd().query_row("SELECT nome FROM usuarios WHERE id=?1", [&id], |r| r.get(0))?;
    let mut saida = Value::Null;
    match acao.as_str() {
        "ativar" | "desativar" => {
            n.bd().execute("UPDATE usuarios SET ativo=?1 WHERE id=?2", params![acao == "ativar", id])?;
        }
        "administrador" | "profissional" => {
            n.bd().execute("UPDATE usuarios SET papel=?1 WHERE id=?2", [&acao, &id])?;
        }
        "redefinir_senha" => {
            let senha = a.bruto("senha");
            validar_senha(&senha)?;
            // Sem a senha antiga não há como recuperar a chave: CPF e telefone precisarão ser informados de novo.
            let chave = nova_chave()?;
            n.bd().execute("UPDATE usuarios SET cpf_cifrado=NULL,telefone_cifrado=NULL WHERE id=?1", [&id])?;
            gravar_senha(n, &id, &senha, &chave, true)?;
            saida = json!({"codigo_recuperacao": gravar_codigo(n, &id, &chave)?});
        }
        _ => return Err(Erro::validacao("Ação desconhecida.")),
    }
    atividade(&n.bd(), s.autor(), &format!("usuario.{acao}"), &id, &nome)?;
    Ok(saida)
}
