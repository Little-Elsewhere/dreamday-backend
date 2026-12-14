use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use dreamday_backend::config::S3Config;
use std::time::Duration;

use dreamday_backend::infra::storage::{S3Storage, Storage, StorageArea};
use secrecy::{ExposeSecret, SecretString};
use uuid::Uuid;

fn read_env(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

fn s3_config() -> S3Config {
    S3Config {
        endpoint: read_env("S3_ENDPOINT", "http://localhost:9000"),
        public_endpoint: read_env("S3_PUBLIC_ENDPOINT", "http://localhost:9000"),
        region: read_env("S3_REGION", "us-east-1"),
        access_key_id: read_env("S3_ACCESS_KEY_ID", "dreamday"),
        secret_access_key: SecretString::from(read_env("S3_SECRET_ACCESS_KEY", "change-me-rustfs")),
        public_bucket: read_env("S3_PUBLIC_BUCKET", "dreamday-public"),
        private_bucket: read_env("S3_PRIVATE_BUCKET", "dreamday-private"),
    }
}

fn admin_client(config: &S3Config) -> Client {
    let credentials = Credentials::new(
        &config.access_key_id,
        config.secret_access_key.expose_secret(),
        None,
        None,
        "storage-test",
    );
    Client::from_conf(
        aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .endpoint_url(&config.endpoint)
            .region(Region::new(config.region.clone()))
            .credentials_provider(credentials)
            .force_path_style(true)
            .build(),
    )
}

async fn ensure_bucket(client: &Client, bucket: &str) {
    if client.head_bucket().bucket(bucket).send().await.is_err() {
        client.create_bucket().bucket(bucket).send().await.unwrap();
    }
}

async fn connect() -> (S3Config, Client, S3Storage) {
    let config = s3_config();
    let client = admin_client(&config);
    ensure_bucket(&client, &config.public_bucket).await;
    ensure_bucket(&client, &config.private_bucket).await;
    let storage = S3Storage::new(&config);
    (config, client, storage)
}

async fn read_object(client: &Client, bucket: &str, key: &str) -> Option<Vec<u8>> {
    let object = client
        .get_object()
        .bucket(bucket)
        .key(key)
        .send()
        .await
        .ok()?;
    Some(object.body.collect().await.unwrap().into_bytes().to_vec())
}

#[tokio::test]
async fn a_private_file_opens_by_presigned_url_until_it_expires() {
    let (config, client, storage) = connect().await;
    let key = format!("tests/{}.webp", Uuid::new_v4());

    storage
        .put(
            StorageArea::Private,
            &key,
            b"private bytes".to_vec(),
            "image/webp",
        )
        .await
        .unwrap();
    assert_eq!(
        read_object(&client, &config.public_bucket, &key).await,
        None
    );
    let url = storage
        .presign_private_get(&key, Duration::from_secs(2))
        .await
        .unwrap();

    let fresh = reqwest::get(&url).await.unwrap();
    assert_eq!(fresh.status(), 200);
    assert_eq!(&fresh.bytes().await.unwrap()[..], b"private bytes");
    tokio::time::sleep(Duration::from_secs(3)).await;
    let expired = reqwest::get(&url).await.unwrap();
    assert_eq!(expired.status(), 403);
}

#[tokio::test]
async fn a_file_moves_from_private_to_public_and_back() {
    let (config, client, storage) = connect().await;
    let key = format!("tests/{}.webp", Uuid::new_v4());
    storage
        .put(StorageArea::Private, &key, b"cover".to_vec(), "image/webp")
        .await
        .unwrap();

    storage
        .move_file((StorageArea::Private, &key), (StorageArea::Public, &key))
        .await
        .unwrap();

    assert_eq!(
        read_object(&client, &config.private_bucket, &key).await,
        None
    );
    let public = client
        .get_object()
        .bucket(&config.public_bucket)
        .key(&key)
        .send()
        .await
        .unwrap();
    assert_eq!(public.content_type(), Some("image/webp"));
    assert_eq!(
        public.cache_control(),
        Some("public, max-age=31536000, immutable")
    );

    storage
        .move_file((StorageArea::Public, &key), (StorageArea::Private, &key))
        .await
        .unwrap();

    assert_eq!(
        read_object(&client, &config.public_bucket, &key).await,
        None
    );
    assert_eq!(
        read_object(&client, &config.private_bucket, &key).await,
        Some(b"cover".to_vec())
    );
}

#[tokio::test]
async fn a_public_file_is_uploaded_then_moved_to_the_private_bucket() {
    let config = s3_config();
    let client = admin_client(&config);
    ensure_bucket(&client, &config.public_bucket).await;
    ensure_bucket(&client, &config.private_bucket).await;
    let storage = S3Storage::new(&config);
    let public_key = format!("tests/{}.webp", Uuid::new_v4());
    let private_key = format!("archive/{public_key}");

    storage
        .put(
            StorageArea::Public,
            &public_key,
            b"image bytes".to_vec(),
            "image/webp",
        )
        .await
        .unwrap();
    let uploaded = client
        .get_object()
        .bucket(&config.public_bucket)
        .key(&public_key)
        .send()
        .await
        .unwrap();
    assert_eq!(uploaded.content_type(), Some("image/webp"));
    assert_eq!(
        uploaded.cache_control(),
        Some("public, max-age=31536000, immutable")
    );

    storage
        .move_file(
            (StorageArea::Public, &public_key),
            (StorageArea::Private, &private_key),
        )
        .await
        .unwrap();

    let gone = client
        .get_object()
        .bucket(&config.public_bucket)
        .key(&public_key)
        .send()
        .await;
    assert!(gone.is_err(), "the public copy is removed");
    let archived = client
        .get_object()
        .bucket(&config.private_bucket)
        .key(&private_key)
        .send()
        .await
        .unwrap();
    let bytes = archived.body.collect().await.unwrap().into_bytes();
    assert_eq!(&bytes[..], b"image bytes");
}
