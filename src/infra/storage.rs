mod error;
mod fake;
mod s3;

use async_trait::async_trait;

pub use error::StorageError;
pub use fake::FakeStorage;
pub use s3::S3Storage;

pub(crate) const PUBLIC_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";

#[async_trait]
pub trait Storage: Send + Sync {
    async fn put_public(
        &self,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), StorageError>;

    async fn move_to_private(
        &self,
        public_key: &str,
        private_key: &str,
    ) -> Result<(), StorageError>;
}
