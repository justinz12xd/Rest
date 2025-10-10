use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::publicacion::{NewPublicacion, UpdatePublicacion};
use crate::state::AppState;
use crate::dto::publicacion_dto::{CreatePublicacionDto, UpdatePublicacionDto, PublicacionResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<PublicacionResponse>>, (StatusCode, String)> {
    let publicaciones = state.publicacion_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = publicaciones.into_iter().map(|p| PublicacionResponse {
        id_publicacion: p.id_publicacion,
        titulo: Some(p.titulo),
        descripcion: Some(p.descripcion),
        fecha_subida: p.fecha_subida.map(|dt| dt.to_rfc3339()),
        estado: p.estado,
        id_usuario: p.id_usuario,
        id_animal: p.id_animal,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<PublicacionResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.publicacion_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(p) => Ok(Json(PublicacionResponse {
            id_publicacion: p.id_publicacion,
            titulo: Some(p.titulo),
            descripcion: Some(p.descripcion),
            fecha_subida: p.fecha_subida.map(|dt| dt.to_rfc3339()),
            estado: p.estado,
            id_usuario: p.id_usuario,
            id_animal: p.id_animal,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreatePublicacionDto>) -> Result<(StatusCode, Json<PublicacionResponse>), (StatusCode, String)> {
    let new = NewPublicacion {
        titulo: payload.titulo.unwrap_or_default(),
        descripcion: payload.descripcion.unwrap_or_default(),
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_animal: payload.id_animal,
    };
    let created = state.publicacion_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(PublicacionResponse {
        id_publicacion: created.id_publicacion,
        titulo: Some(created.titulo),
        descripcion: Some(created.descripcion),
        fecha_subida: created.fecha_subida.map(|dt| dt.to_rfc3339()),
        estado: created.estado,
        id_usuario: created.id_usuario,
        id_animal: created.id_animal,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdatePublicacionDto>) -> Result<Json<PublicacionResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdatePublicacion {
        titulo: payload.titulo,
        descripcion: payload.descripcion,
        fecha_subida: payload.fecha_subida,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_animal: payload.id_animal,
    };
    let updated = state.publicacion_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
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

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.publicacion_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}
