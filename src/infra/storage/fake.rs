use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;

use crate::infra::storage::{Storage, StorageArea, StorageError};

pub const FAKE_PRESIGN_BASE_URL: &str = "https://private.storage.test";

type StoredFile = (Vec<u8>, String);

#[derive(Default)]
pub struct FakeStorage {
    files: Mutex<HashMap<(StorageArea, String), StoredFile>>,
}

impl FakeStorage {
    pub fn object(&self, area: StorageArea, key: &str) -> Option<StoredFile> {
        self.files
            .lock()
            .unwrap()
            .get(&(area, key.to_string()))
            .cloned()
    }

    pub fn public_object(&self, key: &str) -> Option<StoredFile> {
        self.object(StorageArea::Public, key)
    }

    pub fn private_object(&self, key: &str) -> Option<Vec<u8>> {
        self.object(StorageArea::Private, key)
            .map(|(bytes, _)| bytes)
    }

    pub fn keys(&self, area: StorageArea) -> Vec<String> {
        self.files
            .lock()
            .unwrap()
            .keys()
            .filter(|(stored_area, _)| *stored_area == area)
            .map(|(_, key)| key.clone())
            .collect()
    }

    pub fn public_keys(&self) -> Vec<String> {
        self.keys(StorageArea::Public)
    }
}

#[async_trait]
impl Storage for FakeStorage {
    async fn put(
        &self,
        area: StorageArea,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), StorageError> {
        self.files
            .lock()
            .unwrap()
            .insert((area, key.to_string()), (bytes, content_type.to_string()));
        Ok(())
    }

    async fn move_file(
        &self,
        (from_area, from_key): (StorageArea, &str),
        (to_area, to_key): (StorageArea, &str),
    ) -> Result<(), StorageError> {
        let mut files = self.files.lock().unwrap();
        let file = files
            .remove(&(from_area, from_key.to_string()))
            .ok_or_else(|| {
                StorageError::Request(format!("no {from_area:?} object {from_key}").into())
            })?;
        files.insert((to_area, to_key.to_string()), file);
        Ok(())
    }

    async fn presign_private_get(
        &self,
        key: &str,
        expires_in: Duration,
    ) -> Result<String, StorageError> {
        Ok(format!(
            "{FAKE_PRESIGN_BASE_URL}/{key}?expires_in={}",
            expires_in.as_secs()
        ))
    }
}
