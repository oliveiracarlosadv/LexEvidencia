//! Estado central: banco, sessão autenticada e recursos de captura em andamento.
use crate::{
    banco,
    erro::{Erro, Res},
    navegador::Navegador,
    util::{privado, travar},
};
use rusqlite::Connection;
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Arc, Mutex, MutexGuard},
};

#[derive(Clone)]
pub struct Sessao {
    pub id: String,
    pub nome: String,
    pub admin: bool,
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

const BANCO: &str = "lex-evidencia.sqlite";
/// Pasta do banco e das miniaturas, dentro de LEX_EVIDENCIA.
pub const DADOS: &str = "DADOS";

pub struct Nucleo {
    /// Pasta do sistema para o aplicativo. Guarda só o endereço da pasta escolhida e o perfil do navegador de coleta.
    pub local: PathBuf,
    dados: Mutex<PathBuf>,
    /// Pasta escolhida que não foi encontrada ao abrir, com o motivo.
    ausente: Mutex<Option<(PathBuf, String)>>,
    conexao: Mutex<Connection>,
    sessao: Mutex<Option<Sessao>>,
    pub quadro: Mutex<Option<Quadro>>,
    pub navegador: Mutex<Option<Navegador>>,
    /// Impede que dois pedidos simultâneos abram dois navegadores.
    pub abrindo_navegador: Mutex<()>,
    /// Pedido para interromper a captura de página em andamento.
    pub parar_captura: Arc<AtomicBool>,
    /// Impede backup, restauração, migração e gravação de evidência ao mesmo tempo.
    pub arquivos_em_uso: Mutex<()>,
}

fn ler_endereco(local: &Path) -> Option<PathBuf> {
    let v: Value = serde_json::from_slice(&std::fs::read(local.join("pasta.json")).ok()?).ok()?;
    v["pasta"].as_str().map(PathBuf::from)
}
fn gravar_endereco(local: &Path, raiz: &Path) -> Res<()> {
    let tmp = local.join("pasta.json.partial");
    std::fs::write(&tmp, serde_json::to_vec(&serde_json::json!({"pasta": raiz}))?)?;
    std::fs::rename(&tmp, local.join("pasta.json"))?;
    Ok(())
}

pub fn tem_banco(raiz: &Path) -> bool {
    raiz.join(DADOS).join(BANCO).is_file()
}

/// Abre o banco de uma pasta existente. Nunca cria um vazio no lugar de um banco que não foi encontrado.
fn abrir_de(raiz: &Path) -> Res<Connection> {
    if !tem_banco(raiz) {
        return Err(Erro::novo("pasta_indisponivel", "O banco de dados não foi encontrado nesta pasta."));
    }
    let c = banco::abrir(&raiz.join(DADOS).join(BANCO))?;
    // A pasta pode ter mudado de lugar ou de letra de unidade.
    let texto = raiz.to_string_lossy();
    c.execute("UPDATE raizes SET caminho=?1 WHERE ativa=1 AND caminho<>?1", [&texto])?;
    Ok(c)
}

fn contar_usuarios(c: &Connection) -> Res<i64> {
    Ok(c.query_row("SELECT COUNT(*) FROM usuarios", [], |r| r.get(0))?)
}

impl Nucleo {
    pub fn abrir(local: &Path) -> Res<Self> {
        std::fs::create_dir_all(local)?;
        privado(local);
        let (dados, conexao, ausente) = match ler_endereco(local) {
            Some(raiz) => match abrir_de(&raiz) {
                Ok(c) => (raiz.join(DADOS), c, None),
                Err(e) => (local.to_path_buf(), banco::abrir(Path::new(":memory:"))?, Some((raiz, e.mensagem))),
            },
            None => (local.to_path_buf(), banco::abrir(&local.join(BANCO))?, None),
        };
        let n = Self {
            local: local.to_path_buf(),
            dados: Mutex::new(dados),
            ausente: Mutex::new(ausente),
            conexao: Mutex::new(conexao),
            sessao: Mutex::new(None),
            quadro: Mutex::new(None),
            navegador: Mutex::new(None),
            abrindo_navegador: Mutex::new(()),
            parar_captura: Arc::default(),
            arquivos_em_uso: Mutex::new(()),
        };
        n.trazer_banco_antigo();
        Ok(n)
    }

    /// Até a versão 0.1.0, o banco ficava na pasta do sistema. Leva-o para a pasta escolhida.
    /// Se não for possível agora, segue como estava e tenta na próxima abertura.
    fn trazer_banco_antigo(&self) {
        if ler_endereco(&self.local).is_some() {
            return;
        }
        let raiz = crate::armazenamento::raiz_ativa(&self.bd()).ok().filter(|r| r.exigir().is_ok());
        let Some(raiz) = raiz else { return };
        let r = self.mudar_banco(&raiz.caminho, |c| {
            banco::atividade(c, None, "armazenamento.banco_movido", &raiz.caminho.to_string_lossy(), "")
        });
        match r {
            // As miniaturas são refeitas quando necessário.
            Ok(()) => drop(std::fs::remove_dir_all(self.local.join("miniaturas"))),
            Err(e) => eprintln!("O banco continua na pasta do sistema: {}", e.mensagem),
        }
    }

    /// Conexão com o banco. Não é reentrante: não chame duas vezes no mesmo escopo.
    pub fn bd(&self) -> MutexGuard<'_, Connection> {
        travar(&self.conexao)
    }

    pub fn dados(&self) -> PathBuf {
        travar(&self.dados).clone()
    }
    pub fn caminho_banco(&self) -> PathBuf {
        self.dados().join(BANCO)
    }
    pub fn ausente(&self) -> Option<(PathBuf, String)> {
        travar(&self.ausente).clone()
    }

    /// Percebe se a pasta foi apagada, movida ou desconectada com o aplicativo aberto. Sem isso, as gravações
    /// continuariam no banco que foi para a Lixeira.
    pub fn conferir_pasta(&self) {
        let sumiu = || self.dados() != self.local && !self.caminho_banco().is_file();
        if !sumiu() {
            return;
        }
        let mut g = travar(&self.conexao);
        // Uma restauração troca o arquivo do banco com a conexão presa: confere de novo depois dela.
        if !sumiu() {
            return;
        }
        let Ok(vazio) = banco::abrir(Path::new(":memory:")) else { return };
        let dados = self.dados();
        let raiz = dados.parent().unwrap_or(&dados).to_path_buf();
        *g = vazio;
        *travar(&self.dados) = self.local.clone();
        *travar(&self.ausente) =
            Some((raiz, "A pasta foi apagada, movida ou desconectada com o aplicativo aberto.".into()));
        self.sair();
    }

    /// Desiste da pasta que não foi encontrada e volta ao primeiro uso. Nada é apagado: o endereço antigo
    /// fica guardado, e a pasta pode ser escolhida de novo se reaparecer.
    pub fn recomecar(&self) -> Res<()> {
        let mut g = travar(&self.conexao);
        if travar(&self.ausente).is_none() {
            return Err(Erro::permissao());
        }
        let novo = banco::abrir(&self.local.join(BANCO))?;
        let carimbo = chrono::Local::now().format("%Y%m%d-%H%M%S%3f");
        std::fs::rename(self.local.join("pasta.json"), self.local.join(format!("pasta-anterior-{carimbo}.json")))?;
        *g = novo;
        *travar(&self.dados) = self.local.clone();
        *travar(&self.ausente) = None;
        Ok(())
    }

    /// Passa a usar o banco que já existe em uma pasta LEX_EVIDENCIA. Só vale sem usuários no banco atual.
    pub fn usar_pasta(&self, raiz: &Path) -> Res<()> {
        let mut g = travar(&self.conexao);
        if contar_usuarios(&g)? > 0 {
            return Err(Erro::permissao());
        }
        let novo = abrir_de(raiz)?;
        gravar_endereco(&self.local, raiz)?;
        drop(std::mem::replace(&mut *g, novo));
        *travar(&self.dados) = raiz.join(DADOS);
        *travar(&self.ausente) = None;
        // Banco provisório da primeira abertura, ainda sem cadastro.
        let _ = std::fs::remove_file(self.local.join(BANCO));
        Ok(())
    }

    /// Copia o banco para outra pasta, confere a cópia, aplica `ajuste` nela e só então passa a usá-la.
    /// Em caso de falha, nada muda. O banco anterior é renomeado, nunca apagado, salvo se ainda não tiver cadastro.
    pub fn mudar_banco<T>(&self, raiz: &Path, ajuste: impl FnOnce(&mut Connection) -> Res<T>) -> Res<T> {
        let pasta = raiz.join(DADOS);
        std::fs::create_dir_all(&pasta)?;
        privado(&pasta);
        let alvo = pasta.join(BANCO);
        let anterior = self.caminho_banco();
        let mut g = travar(&self.conexao);
        if anterior == alvo {
            return ajuste(&mut g);
        }
        let novo = pasta.join(format!("mudanca-{}.partial", uuid::Uuid::new_v4()));
        let carimbo = chrono::Local::now().format("%Y%m%d-%H%M%S%3f");
        let r = (|| -> Res<(T, Connection)> {
            g.execute("VACUUM INTO ?1", [novo.to_string_lossy()])?;
            let v = {
                let mut c = banco::abrir(&novo)?;
                let ok: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
                let conta = |c: &Connection| -> Res<(i64, i64, i64, i64)> {
                    Ok(c.query_row(
                        "SELECT (SELECT COUNT(*) FROM usuarios),(SELECT COUNT(*) FROM evidencias),
                         (SELECT COUNT(*) FROM arquivos),(SELECT COUNT(*) FROM atividades)",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                    )?)
                };
                if ok != "ok" || conta(&c)? != conta(&g)? {
                    return Err(Erro::novo("conferencia", "A cópia do banco de dados não confere com o original."));
                }
                ajuste(&mut c)?
            };
            if alvo.exists() {
                std::fs::rename(&alvo, pasta.join(format!("banco-anterior-{carimbo}.sqlite")))?;
            }
            std::fs::rename(&novo, &alvo)?;
            let c = banco::abrir(&alvo)?;
            gravar_endereco(&self.local, raiz)?;
            Ok((v, c))
        })();
        let (v, c) = r.inspect_err(|_| {
            let _ = std::fs::remove_file(&novo);
        })?;
        let provisorio = contar_usuarios(&g)? == 0;
        drop(std::mem::replace(&mut *g, c));
        *travar(&self.dados) = pasta;
        if provisorio {
            let _ = std::fs::remove_file(&anterior);
        } else {
            let _ = std::fs::rename(&anterior, anterior.with_file_name(format!("banco-movido-{carimbo}.sqlite")));
        }
        Ok(v)
    }

    pub fn entrar(&self, s: Sessao) {
        *travar(&self.sessao) = Some(s);
    }
    pub fn sair(&self) {
        *travar(&self.sessao) = None;
        *travar(&self.quadro) = None;
    }

    pub fn sessao_atual(&self) -> Option<Sessao> {
        travar(&self.sessao).clone()
    }
    pub fn exigir(&self) -> Res<Sessao> {
        self.sessao_atual().ok_or_else(|| Erro::novo("sessao", "Escolha quem está usando o aplicativo."))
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
        Ok(contar_usuarios(&self.bd())? == 0)
    }

    /// Troca o banco em uso por outro arquivo já validado. O atual é renomeado, nunca apagado.
    pub fn substituir_banco(&self, novo: &Path, guardar_como: &Path) -> Res<()> {
        let atual = self.caminho_banco();
        let mut g = travar(&self.conexao);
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
    /// Texto sem remoção de espaços, usado em conteúdo binário.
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
