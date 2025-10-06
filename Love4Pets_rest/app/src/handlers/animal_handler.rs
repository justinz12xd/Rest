use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewAnimal, UpdateAnimal};
use crate::state::AppState;
use crate::dto::animal_dto::{CreateAnimalDto, UpdateAnimalDto, AnimalResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<AnimalResponse>>, (StatusCode, String)> {
    let animals = state.animal_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = animals.into_iter().map(|a| AnimalResponse {
        id_animal: a.id_animal,
        nombre: a.nombre,
        id_especie: a.id_especie,
        especie: a.especie,
        edad: a.edad,
        estado: a.estado,
        descripcion: a.descripcion,
        fotos: a.fotos,
        estado_adopcion: a.estado_adopcion,
        id_refugio: a.id_refugio,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<AnimalResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.animal_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(a) => Ok(Json(AnimalResponse {
            id_animal: a.id_animal,
            nombre: a.nombre,
            id_especie: a.id_especie,
            especie: a.especie,
            edad: a.edad,
            estado: a.estado,
            descripcion: a.descripcion,
            fotos: a.fotos,
            estado_adopcion: a.estado_adopcion,
            id_refugio: a.id_refugio,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateAnimalDto>) -> Result<(StatusCode, Json<AnimalResponse>), (StatusCode, String)> {
    let new = NewAnimal {
        nombre: payload.nombre,
        id_especie: payload.id_especie,
        edad: payload.edad,
        estado: payload.estado,
        descripcion: payload.descripcion,
        fotos: payload.fotos,
        estado_adopcion: payload.estado_adopcion,
        id_refugio: payload.id_refugio,
    };
    let created = state.animal_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(AnimalResponse {
        id_animal: created.id_animal,
        nombre: created.nombre,
        id_especie: created.id_especie,
        especie: created.especie,
        edad: created.edad,
        estado: created.estado,
        descripcion: created.descripcion,
        fotos: created.fotos,
        estado_adopcion: created.estado_adopcion,
        id_refugio: created.id_refugio,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateAnimalDto>) -> Result<Json<AnimalResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let upd = UpdateAnimal {
        nombre: payload.nombre,
        id_especie: payload.id_especie,
        edad: payload.edad,
        estado: payload.estado,
        descripcion: payload.descripcion,
        fotos: payload.fotos,
        estado_adopcion: payload.estado_adopcion,
        id_refugio: payload.id_refugio,
    };
    let updated = state.animal_service.update(id, upd).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(AnimalResponse {
        id_animal: updated.id_animal,
        nombre: updated.nombre,
        id_especie: updated.id_especie,
        especie: updated.especie,
        edad: updated.edad,
        estado: updated.estado,
        descripcion: updated.descripcion,
        fotos: updated.fotos,
        estado_adopcion: updated.estado_adopcion,
        id_refugio: updated.id_refugio,
    }))
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.animal_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}
