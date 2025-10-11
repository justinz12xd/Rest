use std::sync::Arc;
use crate::ports::storage_port::StoragePort;

pub struct UploadPetImageUseCase<T: StoragePort> {
    pub storage: Arc<T>,
}

impl<T: StoragePort> UploadPetImageUseCase<T> {
    pub fn new(storage: Arc<T>) -> Self {
        Self { storage }
    }

    pub async fn execute(&self, file_bytes: Vec<u8>, file_name: &str) -> Result<String, String> {
        let bucket = "imagenes";
        self.storage.upload(bucket, file_name, file_bytes).await
    }
}
