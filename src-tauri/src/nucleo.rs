//! Estado central: banco, sessão autenticada e recursos de captura em andamento.
use crate::{
    banco,
    erro::{Erro, Res},
    navegador::Navegador,
    seguranca::Chave,
    util::{privado, travar},
};
use rusqlite::Connection;
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct Sessao {
    pub id: String,
    pub nome: String,
    pub admin: bool,
    pub chave: Chave,
}
impl Sessao {
    pub fn autor(&self) -> Option<(&str, &str)> {
        Some((&self.id, &self.nome))
    }
}

/// Tela congelada em memória, à espera da seleção de uma área.
pub struct Quadro {
    pub imagem: image::RgbaImage,
    pub png: Vec<u8>,
    pub momento: chrono::DateTime<chrono::Utc>,
    pub monitor: Value,
}

pub struct Nucleo {
    pub dados: PathBuf,
    conexao: Mutex<Connection>,
    sessao: Mutex<Option<(Sessao, Instant)>>,
    pub quadro: Mutex<Option<Quadro>>,
    pub navegador: Mutex<Option<Navegador>>,
    /// Impede backup, restauração, migração e gravação de evidência ao mesmo tempo.
    pub arquivos_em_uso: Mutex<()>,
}

impl Nucleo {
    pub fn abrir(dados: &Path) -> Res<Self> {
        std::fs::create_dir_all(dados)?;
        privado(dados);
        Ok(Self {
            dados: dados.to_path_buf(),
            conexao: Mutex::new(banco::abrir(&dados.join("lex-evidencia.sqlite"))?),
            sessao: Mutex::new(None),
            quadro: Mutex::new(None),
            navegador: Mutex::new(None),
            arquivos_em_uso: Mutex::new(()),
        })
    }

    /// Conexão com o banco. Não é reentrante: não chame duas vezes no mesmo escopo.
    pub fn bd(&self) -> MutexGuard<'_, Connection> {
        travar(&self.conexao)
    }

    pub fn caminho_banco(&self) -> PathBuf {
        self.dados.join("lex-evidencia.sqlite")
    }

    pub fn entrar(&self, s: Sessao) {
        *travar(&self.sessao) = Some((s, Instant::now()));
    }
    pub fn sair(&self) {
        *travar(&self.sessao) = None;
        *travar(&self.quadro) = None;
    }

    fn limite_inatividade(&self) -> Option<Duration> {
        let m = banco::config(&self.bd(), "bloqueio_minutos")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(15);
        (m > 0).then(|| Duration::from_secs(m * 60))
    }

    /// Consulta a sessão sem renovar o prazo de inatividade.
    pub fn sessao_atual(&self) -> Option<Sessao> {
        let limite = self.limite_inatividade();
        let mut g = travar(&self.sessao);
        if let (Some((_, t)), Some(l)) = (g.as_ref(), limite) {
            if t.elapsed() > l {
                *g = None;
            }
        }
        g.as_ref().map(|(s, _)| s.clone())
    }

    /// Exige sessão válida e renova o prazo de inatividade.
    pub fn exigir(&self) -> Res<Sessao> {
        let s = self.sessao_atual().ok_or_else(|| Erro::novo("sessao", "Sessão encerrada. Entre novamente."))?;
        if let Some((_, t)) = travar(&self.sessao).as_mut() {
            *t = Instant::now();
        }
        Ok(s)
    }
    pub fn exigir_admin(&self) -> Res<Sessao> {
        let s = self.exigir()?;
        if s.admin {
            Ok(s)
        } else {
            Err(Erro::permissao())
        }
    }

    pub fn sem_usuarios(&self) -> Res<bool> {
        Ok(self.bd().query_row("SELECT COUNT(*) FROM usuarios", [], |r| r.get::<_, i64>(0))? == 0)
    }

    /// Troca o banco em uso por outro arquivo já validado. O atual é renomeado, nunca apagado.
    pub fn substituir_banco(&self, novo: &Path, guardar_como: &Path) -> Res<()> {
        let atual = self.caminho_banco();
        let mut g = travar(&self.conexao);
        g.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        let antigo = std::mem::replace(&mut *g, Connection::open_in_memory()?);
        drop(antigo);
        for ext in ["-wal", "-shm"] {
            let mut p = atual.clone().into_os_string();
            p.push(ext);
            let _ = std::fs::remove_file(p);
        }
        let r = (|| -> Res<Connection> {
            std::fs::rename(&atual, guardar_como)?;
            std::fs::copy(novo, &atual)?;
            banco::abrir(&atual)
        })();
        match r {
            Ok(c) => {
                *g = c;
                Ok(())
            }
            Err(e) => {
                if guardar_como.exists() {
                    let _ = std::fs::remove_file(&atual);
                    let _ = std::fs::rename(guardar_como, &atual);
                }
                *g = banco::abrir(&atual)?;
                Err(e)
            }
        }
    }
}

/// Leitura dos argumentos enviados pela interface.
pub struct Args<'a>(pub &'a Value);
impl Args<'_> {
    pub fn opt(&self, k: &str) -> Option<String> {
        self.0.get(k).and_then(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }
    pub fn texto(&self, k: &str, rotulo: &str) -> Res<String> {
        let s = self.opt(k).ok_or_else(|| Erro::validacao(format!("Preencha o campo {rotulo}.")))?;
        if s.chars().count() > 500 {
            return Err(Erro::validacao(format!("O campo {rotulo} é longo demais.")));
        }
        Ok(s)
    }
    /// Texto sem remoção de espaços, usado em senhas.
    pub fn bruto(&self, k: &str) -> String {
        self.0.get(k).and_then(Value::as_str).unwrap_or_default().to_string()
    }
    pub fn longo(&self, k: &str) -> Res<String> {
        let s = self.opt(k).unwrap_or_default();
        if s.chars().count() > 20_000 {
            return Err(Erro::validacao("Texto longo demais (máximo de 20.000 caracteres)."));
        }
        Ok(s)
    }
    pub fn int(&self, k: &str) -> Option<i64> {
        self.0.get(k).and_then(Value::as_i64)
    }
    pub fn logico(&self, k: &str) -> bool {
        self.0.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
    pub fn lista(&self, k: &str) -> Vec<String> {
        self.0
            .get(k)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default()
    }
}
