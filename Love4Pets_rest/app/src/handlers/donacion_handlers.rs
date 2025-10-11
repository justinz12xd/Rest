use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::donacion::{NewDonacion, UpdateDonacion};
use crate::state::AppState;
use crate::dto::donacion_dto::{CreateDonacionDto, UpdateDonacionDto, DonacionResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<DonacionResponse>>, (StatusCode, String)> {
    let donaciones = state.donacion_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = donaciones.into_iter().map(|d| DonacionResponse {
        id_donacion: d.id_donacion,
        monto: d.monto,
        fecha_donacion: d.fecha_donacion.map(|dt| dt.to_rfc3339()),
        id_usuario: d.id_usuario,
        id_causa_urgente: d.id_causa_urgente,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<DonacionResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.donacion_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(d) => Ok(Json(DonacionResponse {
            id_donacion: d.id_donacion,
            monto: d.monto,
            fecha_donacion: d.fecha_donacion.map(|dt| dt.to_rfc3339()),
            id_usuario: d.id_usuario,
            id_causa_urgente: d.id_causa_urgente,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateDonacionDto>) -> Result<(StatusCode, Json<DonacionResponse>), (StatusCode, String)> {
    let new = NewDonacion {
        monto: payload.monto,
        fecha_donacion: payload.fecha_donacion,
        id_usuario: payload.id_usuario,
        id_causa_urgente: payload.id_causa_urgente,
    };
    let created = state.donacion_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(DonacionResponse {
        id_donacion: created.id_donacion,
        monto: created.monto,
        fecha_donacion: created.fecha_donacion.map(|dt| dt.to_rfc3339()),
        id_usuario: created.id_usuario,
        id_causa_urgente: created.id_causa_urgente,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateDonacionDto>) -> Result<Json<DonacionResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateDonacion {
        monto: payload.monto,
        fecha_donacion: payload.fecha_donacion,
        id_usuario: payload.id_usuario,
        id_causa_urgente: payload.id_causa_urgente,
    };
    let updated = state.donacion_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(DonacionResponse {
        id_donacion: updated.id_donacion,
        monto: updated.monto,
        fecha_donacion: updated.fecha_donacion.map(|dt| dt.to_rfc3339()),
        id_usuario: updated.id_usuario,
        id_causa_urgente: updated.id_causa_urgente,
    }))

}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.donacion_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}