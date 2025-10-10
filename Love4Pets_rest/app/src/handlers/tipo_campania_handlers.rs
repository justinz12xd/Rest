use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewTipoCampania, UpdateTipoCampania};
use crate::state::AppState;
use crate::dto::tipo_campania_dto::{CreateTipoCampaniaDto, UpdateTipoCampaniaDto, TipoCampaniaResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<TipoCampaniaResponse>>, (StatusCode, String)> {
    let tipos = state.tipo_campania_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = tipos.into_iter().map(|t| TipoCampaniaResponse {
        id_tipo_campania: t.id_tipo_campania,
        nombre: t.nombre,
        descripcion: t.descripcion,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<TipoCampaniaResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.tipo_campania_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(t) => Ok(Json(TipoCampaniaResponse {
            id_tipo_campania: t.id_tipo_campania,
            nombre: t.nombre,
            descripcion: t.descripcion,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateTipoCampaniaDto>) -> Result<(StatusCode, Json<TipoCampaniaResponse>), (StatusCode, String)> {
    let new = NewTipoCampania {
        nombre: payload.nombre,
        descripcion: payload.descripcion,
    };
    let created = state.tipo_campania_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(TipoCampaniaResponse {
        id_tipo_campania: created.id_tipo_campania,
        nombre: created.nombre,
        descripcion: created.descripcion,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateTipoCampaniaDto>) -> Result<Json<TipoCampaniaResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateTipoCampania {
        nombre: payload.nombre,
        descripcion: payload.descripcion,
    };
    let updated = state.tipo_campania_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match updated {
        Some(t) => Ok(Json(TipoCampaniaResponse {
            id_tipo_campania: t.id_tipo_campania,
            nombre: t.nombre,
            descripcion: t.descripcion,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let deleted = state.tipo_campania_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

