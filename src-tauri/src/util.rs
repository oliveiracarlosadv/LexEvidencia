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

/// Formata o CNPJ ou o CPF de quem atua sem CNPJ.
pub fn documento_formatado(c: &str) -> String {
    if c.len() == 11 {
        return format!("{}.{}.{}-{}", &c[..3], &c[3..6], &c[6..9], &c[9..]);
    }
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

/// Transforma um texto livre em nome de pasta válido no Windows, no macOS e no Linux.
pub fn nome_de_pasta(texto: &str, maximo: usize) -> String {
    let limpo: String =
        texto.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
    let mut nome = String::new();
    for palavra in limpo.split_whitespace() {
        let usado = nome.chars().count();
        if usado > 0 && usado + 1 + palavra.chars().count() > maximo {
            break;
        }
        if usado > 0 {
            nome.push(' ');
        }
        nome.extend(palavra.chars().take(maximo));
    }
    // O Windows ignora ponto e espaço no fim; ponto no início oculta a pasta no macOS e no Linux.
    let nome = nome.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    // Nomes de dispositivos do Windows, com ou sem extensão, não podem ser pastas.
    let base = nome.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let numerado = |p: &str| base.strip_prefix(p).is_some_and(|r| r.len() == 1 && r.as_bytes()[0].is_ascii_digit());
    if ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) || numerado("COM") || numerado("LPT") {
        return format!("_{nome}");
    }
    nome
}

/// Primeiro nome livre: "Motivo.pdf", "Motivo (2).pdf", "Motivo (3).pdf".
pub fn nome_livre(base: &str, extensao: &str, ocupado: impl Fn(&str) -> Res<bool>) -> Res<String> {
    let mut nome = format!("{base}.{extensao}");
    let mut i = 2;
    while ocupado(&nome)? {
        nome = format!("{base} ({i}).{extensao}");
        i += 1;
    }
    Ok(nome)
}

/// Pasta do processo, com uma subpasta por data e, nela, uma por motivo.
pub fn pasta_do_caso(processo: &str, data: &str, motivo: &str) -> String {
    let ou = |t: String, padrao: &str| if t.is_empty() { padrao.to_string() } else { t };
    format!(
        "{}/{data}/{}",
        ou(nome_de_pasta(processo, 40), "Sem processo"),
        ou(nome_de_pasta(motivo, 50), "Sem motivo")
    )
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
        assert_eq!(documento_formatado("11222333000181"), "11.222.333/0001-81");
        assert_eq!(documento_formatado("52998224725"), "529.982.247-25");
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

    #[test]
    fn pasta_com_processo_data_e_motivo() {
        use super::{pasta_do_caso, relativo_seguro};
        let (n, d) = ("0000001-00.2026.8.14.0301", "2026-12-19");
        assert_eq!(pasta_do_caso(n, d, "Ofensa em rede social"), format!("{n}/{d}/Ofensa em rede social"));
        assert_eq!(pasta_do_caso("", d, "Ameaça"), format!("Sem processo/{d}/Ameaça"));
        assert_eq!(pasta_do_caso("../..", d, "..."), format!("Sem processo/{d}/Sem motivo"));
        assert_eq!(pasta_do_caso("../../x", d, "a/b\\c:d*\n\"e\"."), format!("x/{d}/a b c d e"));
        assert_eq!(pasta_do_caso("con", d, "lpt1.txt"), format!("_con/{d}/_lpt1.txt"));
        assert_eq!(pasta_do_caso("Contrato", d, "Compra"), format!("Contrato/{d}/Compra"));
        for (p, m) in [("../../etc", "C:\\x"), ("a\0b", &"palavra ".repeat(40)), ("", &"ç".repeat(400))] {
            let r = pasta_do_caso(p, d, m);
            assert!(relativo_seguro(&format!("EVIDENCIAS/{r}/x")).is_ok() && r.chars().count() <= 103, "{r}");
            assert_eq!(r.split('/').count(), 3);
        }
    }
}
