use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::publicacion_dto::{CreatePublicacionDto, UpdatePublicacionDto, PublicacionResponse};
use domain::models::publicacion::{NewPublicacion, UpdatePublicacion};

/// Get all publicaciones
#[utoipa::path(
    get,
    path = "/publicaciones",
    responses(
        (status = 200, description = "List of publicaciones successfully retrieved", body = Vec<PublicacionResponse>)
    ),
    tag = "publicaciones"
)]
pub async fn get_publicaciones(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<PublicacionResponse>>, (StatusCode, String)> {
    let publicaciones = state.publicacion_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<PublicacionResponse> = publicaciones.into_iter().map(|p| PublicacionResponse {
        id_publicacion: p.id_publicacion,
        titulo: Some(p.titulo),
        descripcion: Some(p.descripcion),
        fecha_subida: p.fecha_subida.map(|dt| dt.to_rfc3339()),
        estado: p.estado,
        id_usuario: p.id_usuario,
        id_animal: p.id_animal,
    }).collect();

    Ok(Json(response))
}

/// Get publicacion by ID
#[utoipa::path(
    get,
    path = "/publicaciones/{id}",
    params(
        ("id" = Uuid, Path, description = "Publicacion ID")
    ),
    responses(
        (status = 200, description = "Publicacion found successfully", body = PublicacionResponse),
        (status = 404, description = "Publicacion not found")
    ),
    tag = "publicaciones"
)]
pub async fn get_publicacion_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<PublicacionResponse>, (StatusCode, String)> {
    let publicacion = state.publicacion_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    match publicacion {
        Some(p) => Ok(Json(PublicacionResponse {
            id_publicacion: p.id_publicacion,
            titulo: Some(p.titulo),
            descripcion: Some(p.descripcion),
            fecha_subida: p.fecha_subida.map(|dt| dt.to_rfc3339()),
            estado: p.estado,
            id_usuario: p.id_usuario,
            id_animal: p.id_animal,
        })),
        None => Err((StatusCode::NOT_FOUND, "Publicacion not found".to_string())),
    }
}

/// Create a new publicacion
#[utoipa::path(
    post,
    path = "/publicaciones",
    request_body = CreatePublicacionDto,
    responses(
        (status = 201, description = "Publicacion created successfully", body = PublicacionResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "publicaciones"
)]
pub async fn create_publicacion(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreatePublicacionDto>
) -> Result<(StatusCode, Json<PublicacionResponse>), (StatusCode, String)> {
    let new_publicacion = NewPublicacion {
        titulo: payload.titulo.unwrap_or_default(),
        descripcion: payload.descripcion.unwrap_or_default(),
        estado: payload.estado,
        id_usuario: Some(payload.id_usuario),
        id_animal: Some(payload.id_animal),
    };

    let publicacion = state.publicacion_service.create(new_publicacion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = PublicacionResponse {
        id_publicacion: publicacion.id_publicacion,
        titulo: Some(publicacion.titulo),
        descripcion: Some(publicacion.descripcion),
        fecha_subida: publicacion.fecha_subida.map(|dt| dt.to_rfc3339()),
        estado: publicacion.estado,
        id_usuario: publicacion.id_usuario,
        id_animal: publicacion.id_animal,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

/// Update an existing publicacion
#[utoipa::path(
    put,
    path = "/publicaciones/{id}",
    params(
        ("id" = Uuid, Path, description = "Publicacion ID")
    ),
    request_body = UpdatePublicacionDto,
    responses(
        (status = 200, description = "Publicacion updated successfully", body = PublicacionResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "Publicacion not found")
    ),
    tag = "publicaciones"
)]
pub async fn update_publicacion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePublicacionDto>
) -> Result<Json<PublicacionResponse>, (StatusCode, String)> {
    let updated_publicacion = UpdatePublicacion {
        titulo: payload.titulo,
        descripcion: payload.descripcion,
        fecha_subida: payload.fecha_subida,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_animal: payload.id_animal,
    };

    let updated = state.publicacion_service.update(id, updated_publicacion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(PublicacionResponse {
        id_publicacion: updated.id_publicacion,
        titulo: Some(updated.titulo),
        descripcion: Some(updated.descripcion),
        fecha_subida: updated.fecha_subida.map(|dt| dt.to_rfc3339()),
        estado: updated.estado,
        id_usuario: updated.id_usuario,
        id_animal: updated.id_animal,
    }))
}

/// Delete publicacion
#[utoipa::path(
    delete,
    path = "/publicaciones/{id}",
    params(
        ("id" = Uuid, Path, description = "Publicacion ID")
    ),
    responses(
        (status = 204, description = "Publicacion deleted successfully"),
        (status = 404, description = "Publicacion not found")
    ),
    tag = "publicaciones"
)]
pub async fn delete_publicacion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.publicacion_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "Publicacion not found".to_string()))
    }
}
