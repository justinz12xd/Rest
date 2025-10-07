use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewEspecie, UpdateEspecie};
use crate::state::AppState;
use crate::dto::especie_dto::{CreateEspecieDto, UpdateEspecieDto, EspecieResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<AnimalResponse>>>, (StatusCode, String)> {
    let especie = state.especie_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = especie.into_iter().map(|e| EspecieResponse {
        id_especie: e.id_especie,
        nombre: e.nombre,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<EspecieResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.especie_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(a) => Ok(Json(EspecieResponse {
            id_especie: a.id_especie,
            nombre: a.nombre,
        })),
        None => Err((StatusCode::NOT_FOUND, "especie not found".into())),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json2<CreateEspecieDto>) -> Result<(StatusCode, Json<EspecieResponse>), (StatusCode, String)> {
    let new = NewEspecie {
        nombre: payload.nombre,
    };
    let created = state.especie_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(EspecieResponse {
        id_especie: created.id_especie,
        nombre: created.nombre,
    })))
}

pub async fn update(State(state): State<Arcz<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateEspecieDto>) -> Result<Json<EspecieResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateEspecie {
        nombre: payload.nombre,
    };
    let updated = state.especie_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match updated {
        Some(e) => Ok(Json(EspecieResponse {
            id_especie: e.id_especie,
            nombre: e.nombre,
        })),
        None => Err((StatusCode::NOT_FOUND, "especie not found".into())),
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.especie_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}