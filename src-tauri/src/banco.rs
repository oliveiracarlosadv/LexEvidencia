//! Esquema do banco SQLite local e registro encadeado de atividades.
use crate::{
    erro::{Erro, Res},
    util::{agora, privado, sha256_bytes},
};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub const VERSAO_ESQUEMA: i64 = 1;

/// Tabelas acrescentadas sem mudar as existentes: valem para bancos novos, antigos e de backups.
const ACRESCIMOS: &str = "CREATE TABLE IF NOT EXISTS clientes(
  id TEXT PRIMARY KEY, usuario_id TEXT NOT NULL REFERENCES usuarios(id), nome TEXT NOT NULL,
  documento TEXT NOT NULL, telefone TEXT NOT NULL, email TEXT NOT NULL, endereco TEXT NOT NULL,
  observacoes TEXT NOT NULL, criado_em TEXT NOT NULL, atualizado_em TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS usuarios_contato(
  usuario_id TEXT PRIMARY KEY REFERENCES usuarios(id), cpf TEXT NOT NULL, telefone TEXT NOT NULL);";

const ESQUEMA: &str = r#"
CREATE TABLE configuracoes(chave TEXT PRIMARY KEY, valor TEXT NOT NULL);

-- As colunas de senha e de dados cifrados são da versão 0.1.1 e anteriores. Ficam vazias nos cadastros novos.
CREATE TABLE usuarios(
  id TEXT PRIMARY KEY, nome TEXT NOT NULL, profissao TEXT NOT NULL, registro TEXT NOT NULL,
  orgao TEXT NOT NULL, uf TEXT NOT NULL, email TEXT NOT NULL UNIQUE COLLATE NOCASE,
  papel TEXT NOT NULL CHECK(papel IN('administrador','profissional')),
  ativo INTEGER NOT NULL DEFAULT 1,
  cpf_mascarado TEXT NOT NULL, cpf_cifrado TEXT, telefone_cifrado TEXT,
  senha_hash TEXT NOT NULL, senha_sal TEXT NOT NULL, chave_senha TEXT NOT NULL,
  recuperacao_sal TEXT NOT NULL, chave_recuperacao TEXT NOT NULL,
  senha_provisoria INTEGER NOT NULL DEFAULT 0,
  falhas INTEGER NOT NULL DEFAULT 0, bloqueado_ate TEXT, criado_em TEXT NOT NULL);

CREATE TABLE escritorio(
  id INTEGER PRIMARY KEY CHECK(id=1), nome TEXT NOT NULL, cnpj TEXT NOT NULL, endereco TEXT NOT NULL,
  telefone TEXT NOT NULL, email TEXT NOT NULL, site TEXT NOT NULL, cor_primaria TEXT NOT NULL,
  cor_secundaria TEXT NOT NULL, logo BLOB, logo_formato TEXT, atualizado_em TEXT NOT NULL);

CREATE TABLE raizes(id TEXT PRIMARY KEY, caminho TEXT NOT NULL, criada_em TEXT NOT NULL,
  ativa INTEGER NOT NULL);
CREATE UNIQUE INDEX uma_raiz_ativa ON raizes(ativa) WHERE ativa=1;

CREATE TABLE evidencias(
  id TEXT PRIMARY KEY, usuario_id TEXT NOT NULL REFERENCES usuarios(id), usuario_nome TEXT NOT NULL,
  criada_em TEXT NOT NULL, criada_local TEXT NOT NULL, fuso TEXT NOT NULL, tipo TEXT NOT NULL,
  url TEXT, dominio TEXT, titulo TEXT, ip_publico TEXT,
  metadados TEXT NOT NULL, metadados_sha256 TEXT NOT NULL,
  raiz_id TEXT NOT NULL REFERENCES raizes(id), pasta TEXT NOT NULL, excluida_em TEXT);
CREATE INDEX evid_data ON evidencias(criada_em);
CREATE INDEX evid_dominio ON evidencias(dominio);

CREATE TABLE arquivos(
  id TEXT PRIMARY KEY, evidencia_id TEXT NOT NULL REFERENCES evidencias(id) ON DELETE CASCADE,
  categoria TEXT NOT NULL CHECK(categoria IN('original','derivado','documento','relatorio')),
  nome TEXT NOT NULL, caminho TEXT NOT NULL UNIQUE, raiz_id TEXT NOT NULL REFERENCES raizes(id),
  formato TEXT NOT NULL, tamanho INTEGER NOT NULL, sha256 TEXT NOT NULL, criado_em TEXT NOT NULL,
  largura INTEGER, altura INTEGER, origem_id TEXT, descricao TEXT NOT NULL DEFAULT '');
CREATE INDEX arq_evid ON arquivos(evidencia_id);

CREATE TABLE complementos(
  evidencia_id TEXT PRIMARY KEY REFERENCES evidencias(id) ON DELETE CASCADE,
  descricao TEXT NOT NULL DEFAULT '', observacoes TEXT NOT NULL DEFAULT '',
  cliente TEXT NOT NULL DEFAULT '', processo TEXT NOT NULL DEFAULT '',
  atualizado_em TEXT NOT NULL, atualizado_por TEXT NOT NULL);
CREATE TABLE complementos_historico(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  evidencia_id TEXT NOT NULL REFERENCES evidencias(id) ON DELETE CASCADE,
  quando TEXT NOT NULL, usuario_nome TEXT NOT NULL, campo TEXT NOT NULL,
  anterior TEXT NOT NULL, novo TEXT NOT NULL);

CREATE TABLE verificacoes(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  evidencia_id TEXT NOT NULL REFERENCES evidencias(id) ON DELETE CASCADE,
  quando TEXT NOT NULL, usuario_nome TEXT NOT NULL, integra INTEGER NOT NULL, detalhe TEXT NOT NULL);

CREATE TABLE backups(
  id TEXT PRIMARY KEY, quando TEXT NOT NULL, tipo TEXT NOT NULL, destino TEXT NOT NULL,
  tamanho INTEGER NOT NULL, arquivos INTEGER NOT NULL, resultado TEXT NOT NULL, detalhe TEXT NOT NULL);

CREATE TABLE atividades(
  seq INTEGER PRIMARY KEY AUTOINCREMENT, quando TEXT NOT NULL, usuario_id TEXT, usuario_nome TEXT NOT NULL,
  acao TEXT NOT NULL, alvo TEXT NOT NULL, detalhe TEXT NOT NULL,
  hash_anterior TEXT NOT NULL, hash TEXT NOT NULL);

CREATE TRIGGER evidencia_imutavel BEFORE UPDATE OF
  id,usuario_id,usuario_nome,criada_em,criada_local,fuso,tipo,url,dominio,titulo,ip_publico,
  metadados,metadados_sha256,pasta ON evidencias
BEGIN SELECT RAISE(ABORT,'Os dados de captura são imutáveis.'); END;
CREATE TRIGGER arquivo_imutavel BEFORE UPDATE OF
  id,evidencia_id,categoria,nome,caminho,formato,tamanho,sha256,criado_em,origem_id ON arquivos
BEGIN SELECT RAISE(ABORT,'O registro de arquivo é imutável.'); END;
CREATE TRIGGER atividade_sem_alteracao BEFORE UPDATE ON atividades
BEGIN SELECT RAISE(ABORT,'O histórico de atividades é imutável.'); END;
CREATE TRIGGER atividade_sem_exclusao BEFORE DELETE ON atividades
BEGIN SELECT RAISE(ABORT,'O histórico de atividades é imutável.'); END;
"#;

pub fn abrir(p: &Path) -> Res<Connection> {
    let c = Connection::open(p)?;
    privado(p);
    // Sem WAL: o banco fica na pasta do usuário, que pode estar em disco externo ou sincronizado,
    // onde um arquivo único e sempre completo é mais seguro.
    c.execute_batch(
        "PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;",
    )?;
    let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if v == 0 {
        c.execute_batch(&format!("BEGIN; {ESQUEMA} PRAGMA user_version={VERSAO_ESQUEMA}; COMMIT;"))?;
    } else if v > VERSAO_ESQUEMA {
        return Err(Erro::novo(
            "versao",
            "O banco foi criado por uma versão mais nova do Lex Evidencia. Atualize o aplicativo.",
        ));
    }
    c.execute_batch(ACRESCIMOS)?;
    Ok(c)
}

pub fn config(c: &Connection, chave: &str) -> Res<Option<String>> {
    Ok(c.query_row("SELECT valor FROM configuracoes WHERE chave=?1", [chave], |r| r.get(0)).optional()?)
}
pub fn definir_config(c: &Connection, chave: &str, valor: &str) -> Res<()> {
    c.execute("INSERT INTO configuracoes VALUES(?1,?2) ON CONFLICT(chave) DO UPDATE SET valor=?2", [chave, valor])?;
    Ok(())
}

fn elo(anterior: &str, campos: [&str; 6]) -> String {
    // JSON evita ambiguidade entre campos vizinhos.
    sha256_bytes(serde_json::json!([anterior, campos]).to_string().as_bytes())
}

/// Registra uma operação, encadeada por hash à anterior.
pub fn atividade(c: &Connection, usuario: Option<(&str, &str)>, acao: &str, alvo: &str, detalhe: &str) -> Res<()> {
    let ant: String = c
        .query_row("SELECT hash FROM atividades ORDER BY seq DESC LIMIT 1", [], |r| r.get(0))
        .optional()?
        .unwrap_or_default();
    let quando = agora();
    let (uid, nome) = usuario.map_or((None, "Sistema"), |(i, n)| (Some(i), n));
    let h = elo(&ant, [&quando, uid.unwrap_or(""), nome, acao, alvo, detalhe]);
    c.execute(
        "INSERT INTO atividades(quando,usuario_id,usuario_nome,acao,alvo,detalhe,hash_anterior,hash)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![quando, uid, nome, acao, alvo, detalhe, ant, h],
    )?;
    Ok(())
}

/// Confere toda a cadeia. Devolve a quantidade e a primeira sequência adulterada, se houver.
pub fn conferir_atividades(c: &Connection) -> Res<(i64, Option<i64>)> {
    let mut st = c.prepare(
        "SELECT seq,quando,IFNULL(usuario_id,''),usuario_nome,acao,alvo,detalhe,hash_anterior,hash
         FROM atividades ORDER BY seq",
    )?;
    let mut linhas = st.query([])?;
    let (mut ant, mut total) = (String::new(), 0);
    while let Some(r) = linhas.next()? {
        let s = |i| r.get::<_, String>(i);
        let (q, u, n, a, al, d, ha, h) = (s(1)?, s(2)?, s(3)?, s(4)?, s(5)?, s(6)?, s(7)?, s(8)?);
        if ha != ant || elo(&ant, [&q, &u, &n, &a, &al, &d]) != h {
            return Ok((total, Some(r.get(0)?)));
        }
        ant = h;
        total += 1;
    }
    Ok((total, None))
}
