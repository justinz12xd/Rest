use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::causa_urgente::{NewCausaUrgente, UpdateCausaUrgente};
use crate::state::AppState;
use crate::dto::causa_urgente_dto::{CreateCausaUrgenteDto, UpdateCausaUrgenteDto, CausaUrgenteResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<CausaUrgenteResponse>>, (StatusCode, String)> {
    let causas = state.causa_urgente_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = causas.into_iter().map(|c| CausaUrgenteResponse {
        id_causa_urgente: c.id_causa_urgente,
        titulo: c.titulo,
        descripcion: c.descripcion,
        meta: c.meta,
        fecha_limite: c.fecha_limite,
        id_refugio: c.id_refugio,
        id_animal: c.id_animal,
        fotos: c.fotos,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<CausaUrgenteResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let c = state.causa_urgente_service.find_by_id(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(CausaUrgenteResponse {
        id_causa_urgente: c.id_causa_urgente,
        titulo: c.titulo,
        descripcion: c.descripcion,
        meta: c.meta,
        fecha_limite: c.fecha_limite,
        id_refugio: c.id_refugio,
        id_animal: c.id_animal,
        fotos: c.fotos,
    }))
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateCausaUrgenteDto>) -> Result<(StatusCode, Json<CausaUrgenteResponse>), (StatusCode, String)> {
    let new = NewCausaUrgente {
        titulo: payload.titulo,
        descripcion: payload.descripcion,
        meta: payload.meta,
        fecha_limite: payload.fecha_limite,
        id_refugio: payload.id_refugio,
        id_animal: payload.id_animal,
        fotos: payload.fotos,
    };
    let created = state.causa_urgente_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(CausaUrgenteResponse {
        id_causa_urgente: created.id_causa_urgente,
        titulo: created.titulo,
        descripcion: created.descripcion,
        meta: created.meta,
        fecha_limite: created.fecha_limite,
        id_refugio: created.id_refugio,
        id_animal: created.id_animal,
        fotos: created.fotos,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateCausaUrgenteDto>) -> Result<Json<CausaUrgenteResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateCausaUrgente {
        titulo: payload.titulo,
        descripcion: payload.descripcion,
        meta: payload.meta,
        fecha_limite: payload.fecha_limite,
        id_refugio: payload.id_refugio,
        id_animal: payload.id_animal,
        fotos: payload.fotos,
    };
    let updated = state.causa_urgente_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(CausaUrgenteResponse {
        id_causa_urgente: updated.id_causa_urgente,
        titulo: updated.titulo,
        descripcion: updated.descripcion,
        meta: updated.meta,
        fecha_limite: updated.fecha_limite,
        id_refugio: updated.id_refugio,
        id_animal: updated.id_animal,
        fotos: updated.fotos,
    }))
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.causa_urgente_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}