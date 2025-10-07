use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewSupervisor, UpdateSupervisor};
use crate::state::AppState;
use crate::dto::supervisor_dto::{CreateSupervisorDto, UpdateSupervisorDto, SupervisorResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<SupervisorResponse>>, (StatusCode, String)> {
    let supervisors = state.supervisor_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = supervisors.into_iter().map(|s| SupervisorResponse {
        id_supervisor: s.id_supervisor,
        nombre: s.nombre,
        total_animales: s.total_animales,
        id_refugio: s.id_refugio,
        id_animal: s.id_animal,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<SupervisorResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.supervisor_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(s) => Ok(Json(SupervisorResponse {
            id_supervisor: s.id_supervisor,
            nombre: s.nombre,
            total_animales: s.total_animales,
            id_refugio: s.id_refugio,
            id_animal: s.id_animal,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateSupervisorDto>) -> Result<(StatusCode, Json<SupervisorResponse>), (StatusCode, String)> {
    let new = NewSupervisor {
        nombre: payload.nombre,
        total_animales: payload.total_animales,
        id_refugio: payload.id_refugio,
        id_animal: payload.id_animal,
    };
    let created = state.supervisor_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(SupervisorResponse {
        id_supervisor: created.id_supervisor,
        nombre: created.nombre,
        total_animales: created.total_animales,
        id_refugio: created.id_refugio,
        id_animal: created.id_animal,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateSupervisorDto>) -> Result<Json<SupervisorResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateSupervisor {
        nombre: payload.nombre,
        total_animales: payload.total_animales,
        id_refugio: payload.id_refugio,
        id_animal: payload.id_animal,
    };
    let updated = state.supervisor_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(SupervisorResponse {
        id_supervisor: updated.id_supervisor,
        nombre: updated.nombre,
        total_animales: updated.total_animales,
        id_refugio: updated.id_refugio,
        id_animal: updated.id_animal,
    }))
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.supervisor_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}