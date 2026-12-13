use async_trait::async_trait;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::primitives::ByteStream;
use secrecy::ExposeSecret;

use crate::config::S3Config;
use crate::infra::storage::{PUBLIC_CACHE_CONTROL, Storage, StorageError};

pub struct S3Storage {
    client: Client,
    public_bucket: String,
    private_bucket: String,
}

impl S3Storage {
    pub fn new(config: &S3Config) -> S3Storage {
        let credentials = Credentials::new(
            &config.access_key_id,
            config.secret_access_key.expose_secret(),
            None,
            None,
            "dreamday-config",
        );
        let sdk_config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .endpoint_url(&config.endpoint)
            .region(Region::new(config.region.clone()))
            .credentials_provider(credentials)
            .force_path_style(true)
            .build();
        S3Storage {
            client: Client::from_conf(sdk_config),
            public_bucket: config.public_bucket.clone(),
            private_bucket: config.private_bucket.clone(),
        }
    }
}

fn request_failed(error: impl std::error::Error + Send + Sync + 'static) -> StorageError {
    StorageError::Request(Box::new(error))
}

#[async_trait]
impl Storage for S3Storage {
    async fn put_public(
        &self,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), StorageError> {
        self.client
            .put_object()
            .bucket(&self.public_bucket)
            .key(key)
            .content_type(content_type)
            .cache_control(PUBLIC_CACHE_CONTROL)
            .body(ByteStream::from(bytes))
            .send()
            .await
            .map_err(request_failed)?;
        Ok(())
    }

    async fn move_to_private(
        &self,
        public_key: &str,
        private_key: &str,
    ) -> Result<(), StorageError> {
        self.client
            .copy_object()
            .copy_source(format!("{}/{public_key}", self.public_bucket))
            .bucket(&self.private_bucket)
            .key(private_key)
            .send()
            .await
            .map_err(request_failed)?;
        self.client
            .delete_object()
            .bucket(&self.public_bucket)
            .key(public_key)
            .send()
            .await
            .map_err(request_failed)?;
        Ok(())
    }
}
