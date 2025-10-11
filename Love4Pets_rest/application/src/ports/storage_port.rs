use async_trait::async_trait;

#[async_trait]
pub trait StoragePort: Send + Sync {
    async fn upload(&self, bucket: &str, path: &str, bytes: Vec<u8>) -> Result<String, String>;
    async fn delete(&self, bucket: &str, path: &str) -> Result<(), String>;
}
