use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::infra::storage::{Storage, StorageError};

#[derive(Default)]
pub struct FakeStorage {
    public: Mutex<HashMap<String, (Vec<u8>, String)>>,
    private: Mutex<HashMap<String, Vec<u8>>>,
}

impl FakeStorage {
    pub fn public_object(&self, key: &str) -> Option<(Vec<u8>, String)> {
        self.public.lock().unwrap().get(key).cloned()
    }

    pub fn private_object(&self, key: &str) -> Option<Vec<u8>> {
        self.private.lock().unwrap().get(key).cloned()
    }

    pub fn public_keys(&self) -> Vec<String> {
        self.public.lock().unwrap().keys().cloned().collect()
    }
}

#[async_trait]
impl Storage for FakeStorage {
    async fn put_public(
        &self,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), StorageError> {
        self.public
            .lock()
            .unwrap()
            .insert(key.to_string(), (bytes, content_type.to_string()));
        Ok(())
    }

    async fn move_to_private(
        &self,
        public_key: &str,
        private_key: &str,
    ) -> Result<(), StorageError> {
        let (bytes, _) = self
            .public
            .lock()
            .unwrap()
            .remove(public_key)
            .ok_or_else(|| {
                StorageError::Request(format!("no public object {public_key}").into())
            })?;
        self.private
            .lock()
            .unwrap()
            .insert(private_key.to_string(), bytes);
        Ok(())
    }
}
