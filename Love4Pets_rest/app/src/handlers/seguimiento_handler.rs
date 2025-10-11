use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::seguimiento::{NewSeguimiento, UpdateSeguimiento};
use crate::state::AppState;
use crate::dto::seguimiento_dto::{CreateSeguimientoDto, UpdateSeguimientoDto, SeguimientoResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<SeguimientoResponse>>, (StatusCode, String)> {
    let seguimientos = state.seguimiento_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = seguimientos.into_iter().map(|s| SeguimientoResponse {
        id_seguimiento: s.id_seguimiento,
        observaciones: s.observaciones,
        fecha_seguimiento: s.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
        id_animal: s.id_animal,
        id_supervisor: s.id_supervisor,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<SeguimientoResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.seguimiento_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(s) => Ok(Json(SeguimientoResponse {
            id_seguimiento: s.id_seguimiento,
            observaciones: s.observaciones,
            fecha_seguimiento: s.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
            id_animal: s.id_animal,
            id_supervisor: s.id_supervisor,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateSeguimientoDto>) -> Result<(StatusCode, Json<SeguimientoResponse>), (StatusCode, String)> {
    let new = NewSeguimiento {
        observaciones: payload.observaciones,
        fecha_seguimiento: payload.fecha_seguimiento,
        id_animal: payload.id_animal,
        id_supervisor: payload.id_supervisor,
    };
    let created = state.seguimiento_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(SeguimientoResponse {
        id_seguimiento: created.id_seguimiento,
        observaciones: created.observaciones,
        fecha_seguimiento: created.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
        id_animal: created.id_animal,
        id_supervisor: created.id_supervisor,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateSeguimientoDto>) -> Result<Json<SeguimientoResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateSeguimiento {
        observaciones: payload.observaciones,
        fecha_seguimiento: payload.fecha_seguimiento,
        id_animal: payload.id_animal,
        id_supervisor: payload.id_supervisor,
    };
    let updated = state.seguimiento_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(SeguimientoResponse {
        id_seguimiento: updated.id_seguimiento,
        observaciones: updated.observaciones,
        fecha_seguimiento: updated.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
        id_animal: updated.id_animal,
        id_supervisor: updated.id_supervisor,
    }))
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.seguimiento_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}
