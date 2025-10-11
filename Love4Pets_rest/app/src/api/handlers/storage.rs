use axum::{
    extract::{Multipart, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use std::sync::Arc;
use tracing::{error, info};

use crate::dto::storage_dto::{
    FileUploadResponse, FileListResponse, FileMetadata, BucketCreateRequest, ErrorResponse
};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct UploadQuery {
    /// Nombre del bucket donde subir el archivo (opcional, usa 'uploads' por defecto)
    bucket: Option<String>,
    /// Carpeta dentro del bucket (opcional)
    folder: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    /// Nombre del bucket a listar (opcional, usa 'uploads' por defecto) 
    bucket: Option<String>,
    /// Carpeta específica a listar (opcional)
    folder: Option<String>,
    /// Límite de archivos a retornar (opcional)
    limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct FileQuery {
    /// Nombre del bucket
    bucket: String,
    /// Ruta del archivo dentro del bucket
    file_path: String,
}

/// Sube un archivo a Supabase Storage
#[utoipa::path(
    post,
    path = "/storage/upload",
    tag = "Storage",
    summary = "Subir archivo",
    description = "Sube un archivo a Supabase Storage. El archivo se subirá al bucket especificado en los query parameters o al bucket 'uploads' por defecto.",
    params(
        ("bucket" = Option<String>, Query, description = "Nombre del bucket"),
        ("folder" = Option<String>, Query, description = "Carpeta dentro del bucket")
    ),
    request_body(
        content_type = "multipart/form-data",
        description = "Archivo a subir"
    ),
    responses(
        (status = 200, description = "Archivo subido exitosamente", body = FileUploadResponse),
        (status = 400, description = "Error en la petición", body = ErrorResponse),
        (status = 500, description = "Error del servidor", body = ErrorResponse)
    )
)]
pub async fn upload_file(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<UploadQuery>,
    mut multipart: Multipart,
) -> Result<Json<FileUploadResponse>, (StatusCode, Json<ErrorResponse>)> {
    let bucket = query.bucket.unwrap_or_else(|| "uploads".to_string());
    
    // Procesar el archivo del multipart
    while let Some(field) = multipart.next_field().await.map_err(|e| {
        error!("Error procesando multipart: {}", e);
        (StatusCode::BAD_REQUEST, Json(ErrorResponse {
            error: "Error procesando el archivo".to_string(),
            code: Some("MULTIPART_ERROR".to_string()),
        }))
    })? {
        
        let filename = field.file_name()
            .ok_or_else(|| {
                (StatusCode::BAD_REQUEST, Json(ErrorResponse {
                    error: "No se proporcionó nombre de archivo".to_string(),
                    code: Some("NO_FILENAME".to_string()),
                }))
            })?
            .to_string();

        let content_type = field.content_type().map(|ct| ct.to_string());
        let data = field.bytes().await.map_err(|e| {
            error!("Error leyendo datos del archivo: {}", e);
            (StatusCode::BAD_REQUEST, Json(ErrorResponse {
                error: "Error leyendo el archivo".to_string(),
                code: Some("READ_ERROR".to_string()),
            }))
        })?;

        // Construir la ruta del archivo
        let file_path = match &query.folder {
            Some(folder) => format!("{}/{}", folder, filename),
            None => filename.clone(),
        };

        info!("Subiendo archivo: {} al bucket: {}", file_path, bucket);

        // Subir archivo usando el servicio de almacenamiento
        match app_state.storage_service.upload_file(&bucket, &file_path, data.to_vec(), content_type.as_deref()).await {
            Ok(_) => {
                let public_url = app_state.storage_service.get_public_url(&bucket, &file_path);
                
                return Ok(Json(FileUploadResponse {
                    filename: filename.clone(),
                    public_url,
                    size: Some(data.len() as u64),
                    mime_type: content_type,
                }));
            }
            Err(e) => {
                error!("Error subiendo archivo: {}", e);
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                    error: format!("Error subiendo archivo: {}", e),
                    code: Some("UPLOAD_ERROR".to_string()),
                })));
            }
        }
    }

    Err((StatusCode::BAD_REQUEST, Json(ErrorResponse {
        error: "No se encontró ningún archivo en la petición".to_string(),
        code: Some("NO_FILE".to_string()),
    })))
}

/// Elimina un archivo de Supabase Storage
#[utoipa::path(
    delete,
    path = "/storage/delete",
    tag = "Storage",
    summary = "Eliminar archivo",
    description = "Elimina un archivo específico del bucket de Supabase Storage.",
    params(
        ("bucket" = String, Query, description = "Nombre del bucket"),
        ("file_path" = String, Query, description = "Ruta del archivo dentro del bucket")
    ),
    responses(
        (status = 200, description = "Archivo eliminado exitosamente"),
        (status = 404, description = "Archivo no encontrado", body = ErrorResponse),
        (status = 500, description = "Error del servidor", body = ErrorResponse)
    )
)]
pub async fn delete_file(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<FileQuery>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    info!("Eliminando archivo: {} del bucket: {}", query.file_path, query.bucket);

    match app_state.storage_service.delete_file(&query.bucket, &query.file_path).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            error!("Error eliminando archivo: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: format!("Error eliminando archivo: {}", e),
                code: Some("DELETE_ERROR".to_string()),
            })))
        }
    }
}

/// Lista archivos en un bucket
#[utoipa::path(
    get,
    path = "/storage/list",
    tag = "Storage",
    summary = "Listar archivos",
    description = "Lista todos los archivos en el bucket especificado o en 'uploads' por defecto.",
    params(
        ("bucket" = Option<String>, Query, description = "Nombre del bucket"),
        ("folder" = Option<String>, Query, description = "Carpeta específica a listar"),
        ("limit" = Option<u32>, Query, description = "Límite de archivos a retornar")
    ),
    responses(
        (status = 200, description = "Lista de archivos obtenida exitosamente", body = FileListResponse),
        (status = 500, description = "Error del servidor", body = ErrorResponse)
    )
)]
pub async fn list_files(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> Result<Json<FileListResponse>, (StatusCode, Json<ErrorResponse>)> {
    let bucket = query.bucket.unwrap_or_else(|| "uploads".to_string());
    
    info!("Listando archivos del bucket: {}", bucket);

    match app_state.storage_service.list_files(&bucket, query.folder.as_deref(), query.limit).await {
        Ok(files) => {
            let file_metadata: Vec<FileMetadata> = files.into_iter().map(|file| {
                let public_url = app_state.storage_service.get_public_url(&bucket, &file.name);
                FileMetadata {
                    name: file.name,
                    size: file.size.unwrap_or(0),
                    created_at: file.created_at.unwrap_or_default(),
                    updated_at: file.updated_at.unwrap_or_default(),
                    mime_type: file.mime_type,
                    public_url,
                }
            }).collect();
            
            let count = file_metadata.len();
            Ok(Json(FileListResponse {
                files: file_metadata,
                count,
            }))
        }
        Err(e) => {
            error!("Error listando archivos: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: format!("Error listando archivos: {}", e),
                code: Some("LIST_ERROR".to_string()),
            })))
        }
    }
}

/// Obtiene la URL pública de un archivo
#[utoipa::path(
    get,
    path = "/storage/url",
    tag = "Storage",
    summary = "Obtener URL pública",
    description = "Obtiene la URL pública de un archivo específico en el bucket.",
    params(
        ("bucket" = String, Query, description = "Nombre del bucket"),
        ("file_path" = String, Query, description = "Ruta del archivo dentro del bucket")
    ),
    responses(
        (status = 200, description = "URL obtenida exitosamente", body = FileUploadResponse),
        (status = 500, description = "Error del servidor", body = ErrorResponse)
    )
)]
pub async fn get_public_url(
    State(app_state): State<Arc<AppState>>,
    Query(query): Query<FileQuery>,
) -> Result<Json<FileUploadResponse>, (StatusCode, Json<ErrorResponse>)> {
    let public_url = app_state.storage_service.get_public_url(&query.bucket, &query.file_path);
    
    Ok(Json(FileUploadResponse {
        filename: query.file_path.split('/').last().unwrap_or(&query.file_path).to_string(),
        public_url,
        size: None,
        mime_type: None,
    }))
}

/// Crea un nuevo bucket
#[utoipa::path(
    post,
    path = "/storage/buckets",
    tag = "Storage",
    summary = "Crear bucket",
    description = "Crea un nuevo bucket en Supabase Storage.",
    request_body = BucketCreateRequest,
    responses(
        (status = 201, description = "Bucket creado exitosamente"),
        (status = 400, description = "Error en la petición", body = ErrorResponse),
        (status = 500, description = "Error del servidor", body = ErrorResponse)
    )
)]
pub async fn create_bucket(
    State(app_state): State<Arc<AppState>>,
    Json(request): Json<BucketCreateRequest>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    info!("Creando bucket: {}", request.bucket_name);

    match app_state.storage_service.create_bucket(&request.bucket_name, request.public).await {
        Ok(_) => Ok(StatusCode::CREATED),
        Err(e) => {
            error!("Error creando bucket: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: format!("Error creando bucket: {}", e),
                code: Some("BUCKET_CREATE_ERROR".to_string()),
            })))
        }
    }
}