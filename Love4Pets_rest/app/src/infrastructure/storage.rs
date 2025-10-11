use anyhow::{Result, Context};
use reqwest::{Client, multipart};
use crate::config::SupabaseConfig;

/// Servicio para interactuar con Supabase Storage
#[derive(Clone)]
pub struct SupabaseStorageService {
    client: Client,
    config: SupabaseConfig,
}

/// Respuesta de subida de archivo
#[derive(serde::Deserialize, Debug)]
pub struct UploadResponse {
    #[serde(rename = "Key")]
    pub key: String,
    #[serde(rename = "Id")]
    pub id: String,
}

/// Metadatos de archivo
#[derive(serde::Deserialize, Debug)]
pub struct FileMetadata {
    pub name: String,
    pub size: Option<u64>,
    pub mime_type: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl SupabaseStorageService {
    /// Crear nueva instancia del servicio
    pub fn new(config: SupabaseConfig) -> Self {
        let client = Client::new();
        Self { client, config }
    }

    /// Subir un archivo a un bucket específico
    pub async fn upload_file(
        &self,
        bucket_name: &str,
        file_path: &str,
        file_data: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<UploadResponse> {
        let url = format!(
            "{}/object/{}/{}",
            self.config.storage_url, bucket_name, file_path
        );

        let mut form = multipart::Form::new()
            .part("file", multipart::Part::bytes(file_data));

        if let Some(ct) = content_type {
            form = form.part("content-type", multipart::Part::text(ct.to_string()));
        }

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.key))
            .multipart(form)
            .send()
            .await
            .context("Failed to send upload request")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Upload failed: {}", error_text);
        }

        let upload_response: UploadResponse = response
            .json()
            .await
            .context("Failed to parse upload response")?;

        Ok(upload_response)
    }

    /// Obtener URL pública de un archivo
    pub fn get_public_url(&self, bucket_name: &str, file_path: &str) -> String {
        format!(
            "{}/object/public/{}/{}",
            self.config.storage_url, bucket_name, file_path
        )
    }

    /// Eliminar un archivo
    pub async fn delete_file(&self, bucket_name: &str, file_path: &str) -> Result<()> {
        let url = format!(
            "{}/object/{}/{}",
            self.config.storage_url, bucket_name, file_path
        );

        let response = self
            .client
            .delete(&url)
            .header("Authorization", format!("Bearer {}", self.config.key))
            .send()
            .await
            .context("Failed to send delete request")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Delete failed: {}", error_text);
        }

        Ok(())
    }

    /// Listar archivos en un bucket
    pub async fn list_files(
        &self,
        bucket_name: &str,
        prefix: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<FileMetadata>> {
        let url = format!("{}/object/list/{}", self.config.storage_url, bucket_name);
        
        // El campo prefix es requerido por la API de Supabase
        let mut body = serde_json::json!({
            "prefix": prefix.unwrap_or("")
        });
        
        if let Some(l) = limit {
            body["limit"] = serde_json::Value::Number(serde_json::Number::from(l));
        }

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("Failed to send list request")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("List failed: {}", error_text);
        }

        let files: Vec<FileMetadata> = response
            .json()
            .await
            .context("Failed to parse list response")?;

        Ok(files)
    }

    /// Obtener metadatos de un archivo específico
    pub async fn get_file_metadata(
        &self,
        bucket_name: &str,
        file_path: &str,
    ) -> Result<FileMetadata> {
        let url = format!(
            "{}/object/info/{}/{}",
            self.config.storage_url, bucket_name, file_path
        );

        let response = self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.config.key))
            .send()
            .await
            .context("Failed to send metadata request")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Get metadata failed: {}", error_text);
        }

        let metadata: FileMetadata = response
            .json()
            .await
            .context("Failed to parse metadata response")?;

        Ok(metadata)
    }

    /// Crear un bucket (solo si tienes permisos de admin)
    pub async fn create_bucket(&self, bucket_name: &str, public: bool) -> Result<()> {
        let url = format!("{}/bucket", self.config.storage_url);

        let payload = serde_json::json!({
            "id": bucket_name,
            "name": bucket_name,
            "public": public
        });

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to send create bucket request")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Create bucket failed: {}", error_text);
        }

        Ok(())
    }
}