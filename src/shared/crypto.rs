mod cipher;
mod error;
mod hmac;
mod key;
#[cfg(test)]
mod test_keys;

pub use self::hmac::hmac;
pub use cipher::{decrypt, encrypt};
pub use error::CryptoError;
pub use key::SecretKey;
