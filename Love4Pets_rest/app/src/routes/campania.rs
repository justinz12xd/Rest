use axum::{extract::{State, Path}, Json, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::campania_dto::{CreateCampaniaDto, UpdateCampaniaDto, CampaniaResponse};
use domain::models::campania::{NewCampania, UpdateCampania};

/// Get all campanias
#[utoipa::path(
    get,
    path = "/campanias",
    responses(
        (status = 200, description = "List of campanias successfully retrieved", body = Vec<CampaniaResponse>)
    ),
    tag = "campanias"
)]
pub async fn get_campanias(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<CampaniaResponse>>, (StatusCode, String)> {
    let campanias = state.campania_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<CampaniaResponse> = campanias.into_iter().map(|c| CampaniaResponse {
        id_campania: c.id_campania,
        id_tipo_campania: c.id_tipo_campania,
        titulo: c.titulo,
        descripcion: c.descripcion,
        fecha_inicio: c.fecha_inicio,
        fecha_fin: c.fecha_fin,
        lugar: c.lugar,
        organizador: c.organizador,
        estado: c.estado,
    }).collect();

    Ok(Json(response))
}

/// Get campania by ID
#[utoipa::path(
    get,
    path = "/campanias/{id}",
    params(
        ("id" = Uuid, Path, description = "Campania ID")
    ),
    responses(
        (status = 200, description = "Campania found successfully", body = CampaniaResponse),
        (status = 404, description = "Campania not found")
    ),
    tag = "campanias"
)]
pub async fn get_campania_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<CampaniaResponse>, (StatusCode, String)> {
    let campania = state.campania_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    match campania {
        Some(c) => Ok(Json(CampaniaResponse {
            id_campania: c.id_campania,
            id_tipo_campania: c.id_tipo_campania,
            titulo: c.titulo,
            descripcion: c.descripcion,
            fecha_inicio: c.fecha_inicio,
            fecha_fin: c.fecha_fin,
            lugar: c.lugar,
            organizador: c.organizador,
            estado: c.estado,
        })),
        None => Err((StatusCode::NOT_FOUND, "Campania not found".to_string()))
    }
}

/// Create new campania
#[utoipa::path(
    post,
    path = "/campanias",
    request_body = CreateCampaniaDto,
    responses(
        (status = 201, description = "Campania created successfully", body = CampaniaResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "campanias"
)]
pub async fn create_campania(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateCampaniaDto>
) -> Result<(StatusCode, Json<CampaniaResponse>), (StatusCode, String)> {
    let new_campania = NewCampania {
        id_tipo_campania: payload.id_tipo_campania,
        titulo: payload.titulo,
        descripcion: payload.descripcion,
        fecha_inicio: payload.fecha_inicio,
        fecha_fin: payload.fecha_fin,
        lugar: payload.lugar,
        organizador: payload.organizador,
        estado: payload.estado,
    };
    
    let created = state.campania_service.create(new_campania).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok((StatusCode::CREATED, Json(CampaniaResponse {
        id_campania: created.id_campania,
        id_tipo_campania: created.id_tipo_campania,
        titulo: created.titulo,
        descripcion: created.descripcion,
        fecha_inicio: created.fecha_inicio,
        fecha_fin: created.fecha_fin,
        lugar: created.lugar,
        organizador: created.organizador,
        estado: created.estado,
    })))
}

/// Update campania
#[utoipa::path(
    put,
    path = "/campanias/{id}",
    params(
        ("id" = Uuid, Path, description = "Campania ID")
    ),
    request_body = UpdateCampaniaDto,
    responses(
        (status = 200, description = "Campania updated successfully", body = CampaniaResponse),
        (status = 404, description = "Campania not found"),
        (status = 400, description = "Invalid input")
    ),
    tag = "campanias"
)]
pub async fn update_campania(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCampaniaDto>
) -> Result<Json<CampaniaResponse>, (StatusCode, String)> {
    let update = UpdateCampania {
        id_tipo_campania: payload.id_tipo_campania,
        titulo: payload.titulo,
        descripcion: payload.descripcion,
        fecha_inicio: payload.fecha_inicio,
        fecha_fin: payload.fecha_fin,
        lugar: payload.lugar,
        organizador: payload.organizador,
        estado: payload.estado,
    };
    
    let updated = state.campania_service.update(id, update).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(CampaniaResponse {
        id_campania: updated.id_campania,
        id_tipo_campania: updated.id_tipo_campania,
        titulo: updated.titulo,
        descripcion: updated.descripcion,
        fecha_inicio: updated.fecha_inicio,
        fecha_fin: updated.fecha_fin,
        lugar: updated.lugar,
        organizador: updated.organizador,
        estado: updated.estado,
    }))
}

/// Delete campania
#[utoipa::path(
    delete,
    path = "/campanias/{id}",
    params(
        ("id" = Uuid, Path, description = "Campania ID")
    ),
    responses(
        (status = 204, description = "Campania deleted successfully"),
        (status = 404, description = "Campania not found")
    ),
    tag = "campanias"
)]
pub async fn delete_campania(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.campania_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(StatusCode::NO_CONTENT)
}