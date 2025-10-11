use async_trait::async_trait;
use reqwest::Client;
use application::ports::storage_port::StoragePort;

pub struct SupabaseStorage {
    client: Client,
    base_url: String,
    api_key: String,
}

impl SupabaseStorage {
    pub fn new(base_url: &str, api_key: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.to_string(),
            api_key: api_key.to_string(),
        }
    }
}

#[async_trait]
impl StoragePort for SupabaseStorage {
    async fn upload(&self, bucket: &str, path: &str, bytes: Vec<u8>) -> Result<String, String> {
        let url = format!("{}/storage/v1/object/{}/{}", self.base_url, bucket, path);

        let res = self.client
            .post(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .body(bytes)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if res.status().is_success() {
            Ok(url)
        } else {
            Err(format!("Error al subir archivo: {}", res.status()))
        }
    }

    async fn delete(&self, bucket: &str, path: &str) -> Result<(), String> {
        let url = format!("{}/storage/v1/object/{}/{}", self.base_url, bucket, path);
        let res = self.client
            .delete(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if res.status().is_success() {
            Ok(())
        } else {
            Err(format!("Error al eliminar archivo: {}", res.status()))
        }
    }
}
