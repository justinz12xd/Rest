use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewCausaUrgente, UpdateCausaUrgente};
use crate::state::AppState;
use crate::dto::causa_urgente_dto::{CreateCausaUrgenteDto, UpdateCausaUrgenteDto, CausaUrgenteResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<CausaUrgenteResponse>>, (StatusCode, String)> {
    let causas = state.causa_urgente_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = causas.into_iter().map(|c| CausaUrgenteResponse {
        id_causa_urgente: c.id_causa_urgente,
        titulo: c.titulo,
        fecha_limite: c.fecha_limite,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<CausaUrgenteResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.causa_urgente_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(c) => Ok(Json(CausaUrgenteResponse {
            id_causa_urgente: c.id_causa_urgente,
            titulo: c.titulo,
            fecha_limite: c.fecha_limite,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateCausaUrgenteDto>) -> Result<(StatusCode, Json<CausaUrgenteResponse>), (StatusCode, String)> {
    let new = NewCausaUrgente {
        titulo: payload.titulo,
        fecha_limite: payload.fecha_limite,
    };
    let created = state.causa_urgente_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(CausaUrgenteResponse {
        id_causa_urgente: created.id_causa_urgente,
        titulo: created.titulo,
        fecha_limite: created.fecha_limite,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateCausaUrgenteDto>) -> Result<Json<CausaUrgenteResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateCausaUrgente {
        titulo: payload.titulo,
        fecha_limite: payload.fecha_limite,
    };
    let updated = state.causa_urgente_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(CausaUrgenteResponse {
        id_causa_urgente: updated.id_causa_urgente,
        titulo: updated.titulo,
        fecha_limite: updated.fecha_limite,
    }))
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.causa_urgente_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}