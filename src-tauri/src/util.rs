//! Funções de apoio: datas, hash, gravação segura e validação de documentos.
use crate::erro::{Erro, Res};
use chrono::{DateTime, SecondsFormat, Utc};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

pub fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn iso(d: DateTime<Utc>) -> String {
    d.to_rfc3339_opts(SecondsFormat::Millis, true)
}
pub fn agora() -> String {
    iso(Utc::now())
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn sha256_bytes(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}

pub fn sha256_leitor(mut r: impl Read) -> Res<(String, u64)> {
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hex(&h.finalize()), total))
}

pub fn sha256_arquivo(p: &Path) -> Res<(String, u64)> {
    sha256_leitor(File::open(p)?)
}

fn parcial(destino: &Path) -> PathBuf {
    let nome = destino.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    destino.with_file_name(format!(".{nome}.partial"))
}

/// Grava em arquivo temporário, sincroniza, renomeia e relê para conferir o hash.
/// Nunca substitui um arquivo existente.
pub fn gravar_novo(destino: &Path, bytes: &[u8]) -> Res<String> {
    if destino.exists() {
        return Err(Erro::novo("existe", format!("O arquivo {} já existe e não será substituído.", destino.display())));
    }
    let esperado = sha256_bytes(bytes);
    let tmp = parcial(destino);
    let r = (|| -> Res<()> {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, destino)?;
        if sha256_arquivo(destino)?.0 != esperado {
            let _ = fs::remove_file(destino);
            return Err(Erro::novo("gravacao", "O arquivo gravado não confere com o conteúdo capturado."));
        }
        Ok(())
    })();
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r.map(|_| esperado)
}

/// Copia conferindo o SHA-256 da origem e do destino. Não substitui arquivos.
pub fn copiar_conferindo(origem: &Path, destino: &Path) -> Res<(String, u64)> {
    if destino.exists() {
        return Err(Erro::novo("existe", format!("O arquivo {} já existe no destino.", destino.display())));
    }
    if let Some(p) = destino.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp = parcial(destino);
    let r = (|| -> Res<(String, u64)> {
        let mut leitor = File::open(origem)?;
        let mut f = File::create(&tmp)?;
        std::io::copy(&mut leitor, &mut f)?;
        f.sync_all()?;
        drop(f);
        let a = sha256_arquivo(origem)?;
        if sha256_arquivo(&tmp)? != a {
            return Err(Erro::novo("copia", format!("A cópia de {} não confere com a origem.", origem.display())));
        }
        fs::rename(&tmp, destino)?;
        Ok(a)
    })();
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

pub fn somente_leitura(p: &Path, valor: bool) {
    // Alguns sistemas de arquivos (exFAT, rede) ignoram a permissão; o hash continua sendo a garantia.
    if let Ok(m) = fs::metadata(p) {
        let mut perm = m.permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            perm.set_mode(if valor { 0o400 } else { 0o600 });
        }
        #[cfg(not(unix))]
        perm.set_readonly(valor);
        let _ = fs::set_permissions(p, perm);
    }
}

pub fn privado(p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let modo = if p.is_dir() { 0o700 } else { 0o600 };
        let _ = fs::set_permissions(p, fs::Permissions::from_mode(modo));
    }
    #[cfg(not(unix))]
    let _ = p;
}

/// Aceita só caminhos relativos simples, sem "..", raiz ou prefixo de unidade.
pub fn relativo_seguro(rel: &str) -> Res<PathBuf> {
    let p = Path::new(rel);
    let ok = !rel.is_empty()
        && !rel.contains('\\')
        && !rel.contains(':')
        && p.components().all(|c| matches!(c, Component::Normal(_)));
    if ok {
        Ok(p.to_path_buf())
    } else {
        Err(Erro::novo("caminho", format!("Caminho inválido: {rel}")))
    }
}

pub fn rel_texto(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

pub fn digitos(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

pub fn cpf_valido(s: &str) -> Option<String> {
    let d = digitos(s);
    let n: Vec<u32> = d.chars().filter_map(|c| c.to_digit(10)).collect();
    if n.len() != 11 || n.iter().all(|x| *x == n[0]) {
        return None;
    }
    for k in [9, 10] {
        let soma: u32 = (0..k).map(|i| n[i] * (k as u32 + 1 - i as u32)).sum();
        if (soma * 10 % 11) % 10 != n[k] {
            return None;
        }
    }
    Some(d)
}

pub fn cpf_mascarado(d: &str) -> String {
    format!("***.{}.{}-**", &d[3..6], &d[6..9])
}

/// Valida CNPJ numérico e alfanumérico (valor do caractere = código ASCII − 48).
pub fn cnpj_valido(s: &str) -> Option<String> {
    let c: String = s.to_ascii_uppercase().chars().filter(char::is_ascii_alphanumeric).collect();
    let b = c.as_bytes();
    if b.len() != 14 || b.iter().all(|x| *x == b[0]) || !b[12..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    for k in [12usize, 13] {
        let soma: u32 = (0..k).map(|i| (b[i] - 48) as u32 * ((k - 1 - i) as u32 % 8 + 2)).sum();
        let r = soma % 11;
        if (if r < 2 { 0 } else { 11 - r }) != (b[k] - 48) as u32 {
            return None;
        }
    }
    Some(c)
}

pub fn cnpj_formatado(c: &str) -> String {
    if c.len() != 14 {
        return c.into();
    }
    format!("{}.{}.{}/{}-{}", &c[..2], &c[2..5], &c[5..8], &c[8..12], &c[12..])
}

pub fn email_valido(s: &str) -> bool {
    let mut p = s.splitn(2, '@');
    let (a, b) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
    !a.is_empty()
        && b.contains('.')
        && !b.contains('@')
        && !b.starts_with('.')
        && !b.ends_with('.')
        && !s.chars().any(char::is_whitespace)
}

/// O Windows devolve caminhos com o prefixo `\\?\`, que confunde outros programas. Em pastas de rede ele vem como
/// `\\?\UNC\servidor\pasta` e precisa voltar a ser `\\servidor\pasta`.
pub fn sem_prefixo_longo(p: &Path) -> PathBuf {
    let t = p.to_string_lossy();
    if let Some(rede) = t.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rede}"));
    }
    t.strip_prefix(r"\\?\").map(PathBuf::from).unwrap_or_else(|| p.to_path_buf())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn documentos() {
        assert!(cpf_valido("529.982.247-25").is_some());
        assert!(cpf_valido("529.982.247-24").is_none());
        assert!(cpf_valido("111.111.111-11").is_none());
        assert_eq!(cpf_mascarado("52998224725"), "***.982.247-**");
        assert!(cnpj_valido("11.222.333/0001-81").is_some());
        assert!(cnpj_valido("11.222.333/0001-80").is_none());
        // Exemplo oficial de CNPJ alfanumérico da Receita Federal.
        assert!(cnpj_valido("12.ABC.345/01DE-35").is_some());
        assert!(cnpj_valido("12.ABC.345/01DE-36").is_none());
    }

    #[test]
    fn hash_conhecido() {
        assert_eq!(sha256_bytes(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn gravacao_nunca_substitui() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.bin");
        gravar_novo(&p, b"um").unwrap();
        assert_eq!(gravar_novo(&p, b"dois").unwrap_err().codigo, "existe");
        assert_eq!(fs::read(&p).unwrap(), b"um");
    }

    #[test]
    fn caminhos_perigosos() {
        for r in ["../x", "/etc/x", "a/../../b", "", "C:\\x", "a\\..\\b"] {
            assert!(relativo_seguro(r).is_err(), "{r}");
        }
        assert!(relativo_seguro("EVIDENCIAS/2026/12/a.png").is_ok());
    }

    #[test]
    fn prefixo_longo_do_windows() {
        let f = |x: &str| super::sem_prefixo_longo(std::path::Path::new(x)).to_string_lossy().to_string();
        assert_eq!(f(r"\\?\C:\Casos"), r"C:\Casos");
        assert_eq!(f(r"\\?\UNC\servidor\casos"), r"\\servidor\casos");
        assert_eq!(f("/Users/x"), "/Users/x");
    }
}
