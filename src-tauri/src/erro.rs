//! Erro único da aplicação, serializável para a interface.
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Erro {
    pub codigo: &'static str,
    pub mensagem: String,
}

pub type Res<T> = Result<T, Erro>;

impl Erro {
    pub fn novo(codigo: &'static str, mensagem: impl Into<String>) -> Self {
        Self { codigo, mensagem: mensagem.into() }
    }
    pub fn validacao(m: impl Into<String>) -> Self {
        Self::novo("validacao", m)
    }
    pub fn interno(m: impl Into<String>) -> Self {
        Self::novo("interno", m)
    }
    pub fn permissao() -> Self {
        Self::novo("permissao", "Você não tem permissão para esta operação.")
    }
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.mensagem)
    }
}
impl std::error::Error for Erro {}

impl From<rusqlite::Error> for Erro {
    fn from(e: rusqlite::Error) -> Self {
        match e {
            rusqlite::Error::QueryReturnedNoRows => Erro::novo("nao_encontrado", "Registro não encontrado."),
            e => Erro::novo("banco", format!("Falha no banco de dados local: {e}")),
        }
    }
}
impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind::*;
        let m = match e.kind() {
            StorageFull => "Não há espaço livre suficiente no disco.".to_string(),
            PermissionDenied => format!("Sem permissão para acessar o arquivo ou a pasta ({e})."),
            NotFound => format!("Arquivo ou pasta não encontrado ({e})."),
            _ => format!("Falha ao acessar o disco: {e}"),
        };
        Erro::novo("disco", m)
    }
}
impl From<serde_json::Error> for Erro {
    fn from(e: serde_json::Error) -> Self {
        Erro::novo("dados", format!("Dados em formato inválido: {e}"))
    }
}
impl From<zip::result::ZipError> for Erro {
    fn from(e: zip::result::ZipError) -> Self {
        Erro::novo("zip", format!("Falha no arquivo compactado: {e}"))
    }
}
impl From<image::ImageError> for Erro {
    fn from(e: image::ImageError) -> Self {
        Erro::novo("imagem", format!("Falha ao processar a imagem: {e}"))
    }
}
impl From<walkdir::Error> for Erro {
    fn from(e: walkdir::Error) -> Self {
        Erro::novo("disco", format!("Falha ao percorrer a pasta: {e}"))
    }
}
