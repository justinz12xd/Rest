use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::adopcion::{Adopcion, NewAdopcion, UpdateAdopcion};
use crate::state::AppState;
use crate::dto::adpcion_dto::{CreateAdopcionDto, UpdateAdopcionDto, AdopcionResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<AdopcionResponse>>, (StatusCode, String)> {
    let adopciones = state.adopcion_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = adopciones.into_iter().map(|a| AdopcionResponse {
        id_adopcion: a.id_adopcion,
        fecha_adopcion: a.fecha_adopcion,
        estado: a.estado,
        id_publicacion: a.id_publicacion,
        id_usuario: a.id_usuario,
    }).collect();
    Ok(Json(res))
}
pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateAdopcionDto>) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    let new = NewAdopcion {
        fecha_adopcion: payload.fecha_adopcion,
        estado: payload.estado,
        id_publicacion: payload.id_publicacion,
        id_usuario: payload.id_usuario,
    };
    let created = state.adopcion_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(AdopcionResponse {
        id_adopcion: created.id_adopcion,
        fecha_adopcion: created.fecha_adopcion,
        estado: created.estado,
        id_publicacion: created.id_publicacion,
        id_usuario: created.id_usuario,
    }))
}
pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.adopcion_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(a) => Ok(Json(AdopcionResponse {
            id_adopcion: a.id_adopcion,
            fecha_adopcion: a.fecha_adopcion,
            estado: a.estado,
            id_publicacion: a.id_publicacion,
            id_usuario: a.id_usuario,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateAdopcionDto>) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateAdopcion {
        fecha_adopcion: payload.fecha_adopcion,
        estado: payload.estado,
        id_publicacion: payload.id_publicacion,
        id_usuario: payload.id_usuario,
    };
    let updated = state.adopcion_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(AdopcionResponse {
        id_adopcion: updated.id_adopcion,
        fecha_adopcion: updated.fecha_adopcion,
        estado: updated.estado,
        id_publicacion: updated.id_publicacion,
        id_usuario: updated.id_usuario,
    }))
}
pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.adopcion_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}