//! Senhas (Argon2id) e cifragem de dados pessoais (XChaCha20-Poly1305).
//!
//! Cada usuário tem uma chave de dados aleatória. Ela é guardada duas vezes, cifrada por chaves
//! derivadas da senha e do código de recuperação. O aplicativo nunca guarda a senha nem o código.
use crate::erro::{Erro, Res};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::{aead::Aead, Key, KeyInit, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

pub type Chave = Zeroizing<[u8; 32]>;

pub fn aleatorio<const N: usize>() -> Res<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|_| Erro::interno("Gerador aleatório indisponível."))?;
    Ok(b)
}

fn argon() -> Res<Argon2<'static>> {
    let p = Params::new(19_456, 2, 1, Some(32)).map_err(|e| Erro::interno(e.to_string()))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, p))
}

pub fn hash_senha(senha: &str) -> Res<String> {
    let sal = SaltString::encode_b64(&aleatorio::<16>()?).map_err(|e| Erro::interno(e.to_string()))?;
    Ok(argon()?.hash_password(senha.as_bytes(), &sal).map_err(|e| Erro::interno(e.to_string()))?.to_string())
}

pub fn confere_senha(senha: &str, hash: &str) -> bool {
    match (PasswordHash::new(hash), argon()) {
        (Ok(h), Ok(a)) => a.verify_password(senha.as_bytes(), &h).is_ok(),
        _ => false,
    }
}

/// Deriva uma chave de cifragem. O sal é diferente do usado no hash de login.
pub fn derivar(segredo: &str, sal_b64: &str) -> Res<Chave> {
    let sal = B64.decode(sal_b64).map_err(|_| Erro::interno("Sal inválido."))?;
    let mut k = Zeroizing::new([0u8; 32]);
    argon()?.hash_password_into(segredo.as_bytes(), &sal, k.as_mut()).map_err(|e| Erro::interno(e.to_string()))?;
    Ok(k)
}

pub fn novo_sal() -> Res<String> {
    Ok(B64.encode(aleatorio::<16>()?))
}
pub fn nova_chave() -> Res<Chave> {
    Ok(Zeroizing::new(aleatorio()?))
}

pub fn cifrar(k: &Chave, dados: &[u8]) -> Res<String> {
    let n = aleatorio::<24>()?;
    let c = XChaCha20Poly1305::new(Key::from_slice(&k[..]))
        .encrypt(XNonce::from_slice(&n), dados)
        .map_err(|_| Erro::interno("Falha ao cifrar."))?;
    Ok(B64.encode([&n[..], &c[..]].concat()))
}

pub fn decifrar(k: &Chave, texto: &str) -> Res<Zeroizing<Vec<u8>>> {
    let falha = || Erro::novo("cifra", "Não foi possível decifrar o dado protegido.");
    let b = B64.decode(texto).map_err(|_| falha())?;
    if b.len() < 24 {
        return Err(falha());
    }
    XChaCha20Poly1305::new(Key::from_slice(&k[..]))
        .decrypt(XNonce::from_slice(&b[..24]), &b[24..])
        .map(Zeroizing::new)
        .map_err(|_| falha())
}

pub fn decifrar_chave(k: &Chave, texto: &str) -> Res<Chave> {
    let b = decifrar(k, texto)?;
    let a: [u8; 32] = b.as_slice().try_into().map_err(|_| Erro::interno("Chave inválida."))?;
    Ok(Zeroizing::new(a))
}

/// 25 símbolos sem caracteres ambíguos (cerca de 124 bits).
pub fn codigo_recuperacao() -> Res<String> {
    const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let b = aleatorio::<25>()?;
    let s: Vec<char> = b.iter().map(|x| A[(x % 32) as usize] as char).collect();
    Ok(s.chunks(5).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-"))
}

pub fn normalizar_codigo(s: &str) -> String {
    s.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

pub fn validar_senha(s: &str) -> Res<()> {
    let n = s.chars().count();
    if n < 10 {
        return Err(Erro::validacao("A senha deve ter pelo menos 10 caracteres."));
    }
    if n > 200 {
        return Err(Erro::validacao("A senha deve ter no máximo 200 caracteres."));
    }
    let letra = s.chars().any(char::is_alphabetic);
    let outro = s.chars().any(|c| !c.is_alphabetic());
    if !letra || !outro {
        return Err(Erro::validacao("A senha deve combinar letras com números ou símbolos."));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn senha_e_cifra() {
        let h = hash_senha("segredo-123").unwrap();
        assert!(h.starts_with("$argon2id$") && !h.contains("segredo"));
        assert!(confere_senha("segredo-123", &h) && !confere_senha("outra", &h));
        let k = nova_chave().unwrap();
        let c = cifrar(&k, b"52998224725").unwrap();
        assert_eq!(decifrar(&k, &c).unwrap().as_slice(), b"52998224725");
        assert!(decifrar(&nova_chave().unwrap(), &c).is_err());
    }
}
