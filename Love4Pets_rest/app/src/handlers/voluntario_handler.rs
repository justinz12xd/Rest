use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewVoluntario, UpdateVoluntario};
use crate::state::AppState;
use crate::dto::voluntario_dto::{CreateVoluntarioDto, UpdateVoluntarioDto, VoluntarioResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<VoluntarioResponse>>, (StatusCode, String)> {
    let voluntarios = state.voluntario_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = voluntarios.into_iter().map(|v| VoluntarioResponse {
        id_voluntario: v.id_voluntario,
        rol: v.rol,
        estado: v.estado,
        id_usuario: v.id_usuario,
        id_refugio: v.id_refugio,
    }).collect();
    Ok(Json(res))
}
pub async fn find_by_id(State(state): State<Arc<AppState>>, Path(id): Path<Uuid>) -> Result<Json<VoluntarioResponse>, (StatusCode, String)> {   
    let opt = state.voluntario_service.find_by_id(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(v) => Ok(Json(VoluntarioResponse {
            id_voluntario: v.id_voluntario,
            nombre: v.nombre,
            apellido: v.apellido,
            telefono: v.telefono,
            email: v.email,
            id_campania: v.id_campania,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}
pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateVoluntarioDto>) -> Result<(StatusCode, Json<VoluntarioResponse>), (StatusCode, String)> {
    let new = NewVoluntario {
        rol: payload.rol,
        estado: payload.estado,        
        id_usuario: payload.id_usuario,
        id_campania: payload.id_campania,
    };
    let created = state.voluntario_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(VoluntarioResponse {
        id_voluntario: created.id_voluntario,
        rol: created.rol,
        estado: created.estado,
        id_usuario: created.id_usuario,
        id_campania: created.id_campania,
    })))
}
pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<Uuid>, Json(payload): Json<UpdateVoluntarioDto>) -> Result<Json<VoluntarioResponse>, (StatusCode, String)> {
    let update = UpdateVoluntario {
        rol: payload.rol,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_campania: payload.id_campania,
    };
    let updated = state.voluntario_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match updated {
        Some(v) => Ok(Json(VoluntarioResponse {
            id_voluntario: v.id_voluntario,
            rol: v.rol,
            estado: v.estado,
            id_usuario: v.id_usuario,
            id_campania: v.id_campania,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<Uuid>) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.voluntario_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}