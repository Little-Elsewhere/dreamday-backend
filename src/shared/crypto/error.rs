#[derive(Debug, PartialEq, thiserror::Error)]
pub enum CryptoError {
    #[error("stored value could not be decrypted")]
    Decrypt,
}
