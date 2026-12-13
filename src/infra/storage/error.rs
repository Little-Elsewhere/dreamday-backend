use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("storage request failed")]
    Request(#[source] Box<dyn Error + Send + Sync>),
}
