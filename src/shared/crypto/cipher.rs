use aes_gcm::aead::{Aead, Generate};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

use crate::shared::crypto::{CryptoError, SecretKey};

const KEY_VERSION: u8 = 1;
const NONCE_LENGTH: usize = 12;
const HEADER_LENGTH: usize = 1 + NONCE_LENGTH;

pub(crate) fn encrypt(key: &SecretKey, plaintext: &str) -> Vec<u8> {
    let nonce = Nonce::generate();
    let ciphertext = cipher(key)
        .encrypt(&nonce, plaintext.as_bytes())
        .expect("AES-GCM encrypts any value shorter than 64 GiB");

    let mut stored = Vec::with_capacity(HEADER_LENGTH + ciphertext.len());
    stored.push(KEY_VERSION);
    stored.extend_from_slice(&nonce);
    stored.extend_from_slice(&ciphertext);
    stored
}

#[cfg_attr(not(test), expect(dead_code))]
pub(crate) fn decrypt(key: &SecretKey, stored: &[u8]) -> Result<String, CryptoError> {
    if stored.len() < HEADER_LENGTH || stored[0] != KEY_VERSION {
        return Err(CryptoError::Decrypt);
    }

    let nonce = Nonce::try_from(&stored[1..HEADER_LENGTH]).map_err(|_| CryptoError::Decrypt)?;
    let plaintext = cipher(key)
        .decrypt(&nonce, &stored[HEADER_LENGTH..])
        .map_err(|_| CryptoError::Decrypt)?;

    String::from_utf8(plaintext).map_err(|_| CryptoError::Decrypt)
}

fn cipher(key: &SecretKey) -> Aes256Gcm {
    Aes256Gcm::new(&key.bytes().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::crypto::test_keys::{KEY, OTHER_KEY, key};

    #[test]
    fn decrypts_what_it_encrypted() {
        let stored = encrypt(&key(KEY), "an@example.com");

        assert_eq!(
            decrypt(&key(KEY), &stored),
            Ok("an@example.com".to_string())
        );
    }

    #[test]
    fn stores_key_version_nonce_ciphertext_and_tag() {
        let stored = encrypt(&key(KEY), "Nguyễn Văn An");

        assert_eq!(stored[0], 1);
        assert_eq!(stored.len(), 1 + 12 + "Nguyễn Văn An".len() + 16);
    }

    #[test]
    fn encrypting_the_same_value_twice_gives_different_results() {
        let first = encrypt(&key(KEY), "an@example.com");
        let second = encrypt(&key(KEY), "an@example.com");

        assert_ne!(first, second);
    }

    #[test]
    fn decrypting_with_the_wrong_key_fails() {
        let stored = encrypt(&key(KEY), "an@example.com");

        assert_eq!(decrypt(&key(OTHER_KEY), &stored), Err(CryptoError::Decrypt));
    }

    #[test]
    fn decrypting_tampered_data_fails() {
        let mut stored = encrypt(&key(KEY), "an@example.com");
        let last = stored.len() - 1;
        stored[last] ^= 1;

        assert_eq!(decrypt(&key(KEY), &stored), Err(CryptoError::Decrypt));
    }

    #[test]
    fn decrypting_an_unknown_key_version_fails() {
        let mut stored = encrypt(&key(KEY), "an@example.com");
        stored[0] = 2;

        assert_eq!(decrypt(&key(KEY), &stored), Err(CryptoError::Decrypt));
    }

    #[test]
    fn decrypting_data_that_is_too_short_fails() {
        assert_eq!(decrypt(&key(KEY), &[1, 2, 3]), Err(CryptoError::Decrypt));
    }
}
