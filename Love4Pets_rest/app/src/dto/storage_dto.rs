use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FileUploadResponse {
    /// Nombre del archivo subido
    pub filename: String,
    /// URL pública del archivo
    pub public_url: String,
    /// Tamaño del archivo en bytes
    pub size: Option<u64>,
    /// Tipo MIME del archivo
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FileMetadata {
    /// Nombre del archivo
    pub name: String,
    /// Tamaño del archivo en bytes
    pub size: u64,
    /// Fecha de creación
    pub created_at: String,
    /// Fecha de última modificación
    pub updated_at: String,
    /// Tipo MIME del archivo
    pub mime_type: Option<String>,
    /// URL pública del archivo
    pub public_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FileListResponse {
    /// Lista de archivos en el bucket
    pub files: Vec<FileMetadata>,
    /// Número total de archivos
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BucketCreateRequest {
    /// Nombre del bucket a crear
    pub bucket_name: String,
    /// Si el bucket debe ser público
    #[serde(default)]
    pub public: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    /// Mensaje de error
    pub error: String,
    /// Código de error opcional
    pub code: Option<String>,
}