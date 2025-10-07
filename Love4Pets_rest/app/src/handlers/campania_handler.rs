use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewCampania, UpdateCampania};
use crate::state::AppState;
use crate::dto::campania_dto::{CreateCampaniaDto, UpdateCampaniaDto, CampaniaResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<CampaniaResponse>>, (StatusCode, String)> {
    let campanias = state.campania_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = campanias.into_iter().map(|c| CampaniaResponse {
        id_campania: c.id_campania,
        nombre: c.nombre,
        descripcion: c.descripcion,
        fecha_inicio: c.fecha_inicio,
        fecha_fin: c.fecha_fin,
        lugar: c.lugar,
        organizador: c.organizador,
        estado: c.estado,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<CampaniaResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.campania_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(c) => Ok(Json(CampaniaResponse {
            id_campania: c.id_campania,
            nombre: c.nombre,
            descripcion: c.descripcion,
            fecha_inicio: c.fecha_inicio,
            fecha_fin: c.fecha_fin,
            lugar: c.lugar,
            organizador: c.organizador,
            estado: c.estado,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateCampaniaDto>) -> Result<(StatusCode, Json<CampaniaResponse>), (StatusCode, String)> {
    let new = NewCampania {
        nombre: payload.nombre,
        descripcion: payload.descripcion,
        fecha_inicio: payload.fecha_inicio,
        fecha_fin: payload.fecha_fin,
        lugar: payload.lugar,
        organizador: payload.organizador,
        estado: payload.estado,
    };
    let created = state.campania_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(CampaniaResponse {
        id_campania: created.id_campania,
        nombre: created.nombre,
        descripcion: created.descripcion,
        fecha_inicio: created.fecha_inicio,
        fecha_fin: created.fecha_fin,
        lugar: created.lugar,
        organizador: created.organizador,
        estado: created.estado,
    })))
}
pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateCampaniaDto>) -> Result<Json<CampaniaResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateCampania {
        nombre: payload.nombre,
        descripcion: payload.descripcion,
        fecha_inicio: payload.fecha_inicio,
        fecha_fin: payload.fecha_fin,
        lugar: payload.lugar,
        organizador: payload.organizador,
        estado: payload.estado,
    };
    let updated = state.campania_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match updated {
        Some(c) => Ok(Json(CampaniaResponse {
            id_campania: c.id_campania,
            nombre: c.nombre,
            descripcion: c.descripcion,
            fecha_inicio: c.fecha_inicio,
            fecha_fin: c.fecha_fin,
            lugar: c.lugar,
            organizador: c.organizador,
            estado: c.estado,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let deleted = state.campania_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}