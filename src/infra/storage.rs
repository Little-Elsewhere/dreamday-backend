mod error;
mod fake;
mod s3;

use std::time::Duration;

use async_trait::async_trait;

pub use error::StorageError;
pub use fake::{FAKE_PRESIGN_BASE_URL, FakeStorage};
pub use s3::S3Storage;

pub(crate) const PUBLIC_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StorageArea {
    Public,
    Private,
}

#[async_trait]
pub trait Storage: Send + Sync {
    async fn put(
        &self,
        area: StorageArea,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), StorageError>;

    async fn move_file(
        &self,
        from: (StorageArea, &str),
        to: (StorageArea, &str),
    ) -> Result<(), StorageError>;

    async fn presign_private_get(
        &self,
        key: &str,
        expires_in: Duration,
    ) -> Result<String, StorageError>;
}
