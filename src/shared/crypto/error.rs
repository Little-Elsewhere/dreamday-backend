#[derive(Debug, PartialEq, thiserror::Error)]
pub(crate) enum CryptoError {
    #[error("stored value could not be decrypted")]
    Decrypt,
}
