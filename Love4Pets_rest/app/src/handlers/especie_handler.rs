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
        Some(a) => Ok(Json(EspecieResponse
            d_especie: a.id_especie,
            nombre: a.nombre,
        )) {

        }
    }
}