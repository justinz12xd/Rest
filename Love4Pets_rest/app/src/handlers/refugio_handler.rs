use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::refugio_dto::{CreateRefugioDto, UpdateRefugioDto, RefugioResponse};
use domain::models::refugio::{NewRefugio, UpdateRefugio};

pub async fn list_refugios(State(state): State<Arc<AppState>>) -> Result<Json<Vec<RefugioResponse>>, (StatusCode, String)> {
    let refugios = state.refugio_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let response: Vec<RefugioResponse> = refugios.into_iter().map(|r| RefugioResponse {
        id_refugio: r.id_refugio,
        nombre: r.nombre,
        direccion: r.direccion,
        telefono: r.telefono,
        descripcion: r.descripcion,
    }).collect();
    Ok(Json(response))
}
pub async fn get_refugio_by_id(State(state): State<Arc<AppState>>, Path(id): Path<Uuid>) -> Result<Json<RefugioResponse>, (StatusCode, String)> {
    let refugio = state.refugio_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let response = RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    };
    Ok(Json(response))
}
pub async fn create_refugio(State(state): State<Arc<AppState>>, Json(payload): Json<CreateRefugioDto>) -> Result<(StatusCode, Json<RefugioResponse>), (StatusCode, String)> {
    let new = NewRefugio {
        nombre: payload.nombre,
        direccion: payload.direccion,
        telefono: payload.telefono,
        descripcion: payload.descripcion,
    };
    let created = state.refugio_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(RefugioResponse {
        id_refugio: created.id_refugio,
        nombre: created.nombre,
        direccion: created.direccion,
        telefono: created.telefono,
        descripcion: created.descripcion,
    })))
}

pub async fn update_refugio(State(state): State<Arc<AppState>>, Path(id): Path<Uuid>, Json(payload): Json<UpdateRefugioDto>) -> Result<Json<RefugioResponse>, (StatusCode, String)> {
    let update = UpdateRefugio {
        nombre: payload.nombre,
        direccion: payload.direccion,
        telefono: payload.telefono,
        descripcion: payload.descripcion,
    };
    let updated = state.refugio_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match updated {
        Some(r) => Ok(Json(RefugioResponse {
            id_refugio: r.id_refugio,
            nombre: r.nombre,
            direccion: r.direccion,
            telefono: r.telefono,
            descripcion: r.descripcion,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}
pub async fn delete_refugio(State(state): State<Arc<AppState>>, Path(id): Path<Uuid>) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.refugio_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}
