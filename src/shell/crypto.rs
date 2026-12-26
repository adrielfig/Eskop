//! What OpenSSL does for the systems that have no such functions of their own.

use openssl::symm::{Cipher, decrypt_aead, encrypt_aead};

const NONCE: usize = 12;
const TAG: usize = 16;

/// Only who has the key can read it again, with `unseal`.
pub fn seal(key: &[u8], text: &str) -> Result<Vec<u8>, String> {
    let (nonce, mut tag) = (random::<NONCE>(), [0; TAG]);
    let hidden =
        encrypt_aead(Cipher::aes_256_gcm(), key, Some(&nonce), &[], text.as_bytes(), &mut tag);
    Ok([&nonce[..], &tag, &hidden.map_err(|e| e.to_string())?].concat())
}

pub fn unseal(key: &[u8], secret: &[u8]) -> Result<String, String> {
    let damaged = "the password could not be read";
    let (nonce, rest) = secret.split_at_checked(NONCE).ok_or(damaged)?;
    let (tag, hidden) = rest.split_at_checked(TAG).ok_or(damaged)?;
    let text = decrypt_aead(Cipher::aes_256_gcm(), key, Some(nonce), &[], hidden, tag);
    String::from_utf8(text.map_err(|_| damaged)?).map_err(|_| damaged.into())
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    openssl::rand::rand_bytes(&mut bytes).expect("the system gave no random numbers");
    bytes
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    openssl::sha::sha256(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_come_back() {
        let key = random::<32>();
        let secret = seal(&key, "pässword").unwrap();
        assert!(!secret.windows(4).any(|w| w == b"word"));
        assert_eq!(unseal(&key, &secret).unwrap(), "pässword");
        assert!(unseal(&random::<32>(), &secret).is_err());
        assert!(unseal(&key, b"junk").is_err());
    }

    #[test]
    fn hashes_are_right() {
        assert_eq!(sha256(b"abc")[..4], [0xba, 0x78, 0x16, 0xbf]);
        assert_ne!(random::<16>(), random::<16>());
    }
}
