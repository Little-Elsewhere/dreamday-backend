use std::time::Duration;

use async_trait::async_trait;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::MetadataDirective;
use secrecy::ExposeSecret;

use crate::config::S3Config;
use crate::infra::storage::{PUBLIC_CACHE_CONTROL, Storage, StorageArea, StorageError};

pub struct S3Storage {
    client: Client,
    presign_client: Client,
    public_bucket: String,
    private_bucket: String,
}

impl S3Storage {
    pub fn new(config: &S3Config) -> S3Storage {
        S3Storage {
            client: client_for(config, &config.endpoint),
            presign_client: client_for(config, &config.public_endpoint),
            public_bucket: config.public_bucket.clone(),
            private_bucket: config.private_bucket.clone(),
        }
    }

    fn bucket(&self, area: StorageArea) -> &str {
        match area {
            StorageArea::Public => &self.public_bucket,
            StorageArea::Private => &self.private_bucket,
        }
    }
}

fn client_for(config: &S3Config, endpoint: &str) -> Client {
    let credentials = Credentials::new(
        &config.access_key_id,
        config.secret_access_key.expose_secret(),
        None,
        None,
        "dreamday-config",
    );
    let sdk_config = aws_sdk_s3::Config::builder()
        .behavior_version(BehaviorVersion::latest())
        .endpoint_url(endpoint)
        .region(Region::new(config.region.clone()))
        .credentials_provider(credentials)
        .force_path_style(true)
        .build();
    Client::from_conf(sdk_config)
}

fn request_failed(error: impl std::error::Error + Send + Sync + 'static) -> StorageError {
    StorageError::Request(Box::new(error))
}

#[async_trait]
impl Storage for S3Storage {
    async fn put(
        &self,
        area: StorageArea,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), StorageError> {
        let mut request = self
            .client
            .put_object()
            .bucket(self.bucket(area))
            .key(key)
            .content_type(content_type)
            .body(ByteStream::from(bytes));
        if area == StorageArea::Public {
            request = request.cache_control(PUBLIC_CACHE_CONTROL);
        }
        request.send().await.map_err(request_failed)?;
        Ok(())
    }

    async fn move_file(
        &self,
        (from_area, from_key): (StorageArea, &str),
        (to_area, to_key): (StorageArea, &str),
    ) -> Result<(), StorageError> {
        let mut copy = self
            .client
            .copy_object()
            .copy_source(format!("{}/{from_key}", self.bucket(from_area)))
            .bucket(self.bucket(to_area))
            .key(to_key);
        if to_area == StorageArea::Public {
            let source = self
                .client
                .head_object()
                .bucket(self.bucket(from_area))
                .key(from_key)
                .send()
                .await
                .map_err(request_failed)?;
            copy = copy
                .metadata_directive(MetadataDirective::Replace)
                .set_content_type(source.content_type)
                .cache_control(PUBLIC_CACHE_CONTROL);
        }
        copy.send().await.map_err(request_failed)?;
        self.client
            .delete_object()
            .bucket(self.bucket(from_area))
            .key(from_key)
            .send()
            .await
            .map_err(request_failed)?;
        Ok(())
    }

    async fn presign_private_get(
        &self,
        key: &str,
        expires_in: Duration,
    ) -> Result<String, StorageError> {
        let presigning = PresigningConfig::expires_in(expires_in).map_err(request_failed)?;
        let request = self
            .presign_client
            .get_object()
            .bucket(&self.private_bucket)
            .key(key)
            .presigned(presigning)
            .await
            .map_err(request_failed)?;
        Ok(request.uri().to_string())
    }
}
