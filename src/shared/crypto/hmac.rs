use ::hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::shared::crypto::SecretKey;

type HmacSha256 = Hmac<Sha256>;

pub(crate) fn hmac(key: &SecretKey, value: &str) -> Vec<u8> {
    let mut mac =
        HmacSha256::new_from_slice(&key.bytes()).expect("HMAC accepts keys of any length");
    mac.update(value.as_bytes());
    mac.finalize().into_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::crypto::test_keys::{KEY, OTHER_KEY, key};

    #[test]
    fn hmac_is_stable_for_the_same_key_and_value() {
        assert_eq!(
            hmac(&key(KEY), "an@example.com"),
            hmac(&key(KEY), "an@example.com")
        );
        assert_eq!(hmac(&key(KEY), "an@example.com").len(), 32);
    }

    #[test]
    fn hmac_differs_by_value_and_by_key() {
        assert_ne!(
            hmac(&key(KEY), "an@example.com"),
            hmac(&key(KEY), "binh@example.com")
        );
        assert_ne!(
            hmac(&key(KEY), "an@example.com"),
            hmac(&key(OTHER_KEY), "an@example.com")
        );
    }
}
