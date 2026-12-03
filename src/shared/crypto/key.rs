use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

#[derive(Clone, PartialEq)]
pub struct SecretKey([u8; 32]);

impl SecretKey {
    pub fn from_base64(value: &str) -> Option<SecretKey> {
        let bytes = STANDARD.decode(value.trim()).ok()?;
        let key: [u8; 32] = bytes.try_into().ok()?;
        Some(SecretKey(key))
    }

    pub(super) fn bytes(&self) -> [u8; 32] {
        self.0
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretKey(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::crypto::test_keys::{KEY, key};

    #[test]
    fn reads_a_32_byte_base64_key() {
        assert_eq!(key(KEY), SecretKey([1; 32]));
    }

    #[test]
    fn rejects_keys_that_are_not_32_bytes_of_base64() {
        assert_eq!(SecretKey::from_base64("AwMDAwMDAwMDAwMDAwMDAw=="), None);
        assert_eq!(SecretKey::from_base64("not base64!"), None);
        assert_eq!(SecretKey::from_base64(""), None);
    }

    #[test]
    fn debug_output_hides_the_key() {
        assert_eq!(format!("{:?}", key(KEY)), "SecretKey(..)");
    }
}
