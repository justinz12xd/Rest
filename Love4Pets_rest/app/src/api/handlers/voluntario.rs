use axum::{
    extract::{State, Path, Json},
    http::StatusCode,
};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::voluntario_dto::{CreateVoluntarioDto, UpdateVoluntarioDto, VoluntarioResponse};
use domain::models::voluntario::{NewVoluntario, UpdateVoluntario};


/// Get all voluntarios
#[utoipa::path(
    get,
    path = "/voluntarios",
    responses(
        (status = 200, description = "List of voluntarios successfully retrieved", body = Vec<VoluntarioResponse>)
    ),
    tag = "voluntarios"
)]
pub async fn list_voluntarios(State(state): State<Arc<AppState>>) -> Result<Json<Vec<VoluntarioResponse>>, (StatusCode, String)> {
    let voluntarios = state.voluntario_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<VoluntarioResponse> = voluntarios.into_iter().map(|v| VoluntarioResponse {
        id_voluntario: v.id_voluntario,
        rol: v.rol,
        estado: v.estado,
        id_usuario: v.id_usuario,
        id_campania: v.id_campania,
    }).collect();
    
    Ok(Json(response))
}
#[utoipa::path(
    get,
    path = "/voluntarios/{id}",
    responses(
        (status = 200, description = "Voluntario found successfully", body = VoluntarioResponse),
        (status = 404, description = "Voluntario not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Voluntario database id")
    ),
    tag = "voluntarios"
)]
pub async fn find_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<VoluntarioResponse>, (StatusCode, String)> {
    let voluntario = state.voluntario_service.find_by_id(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = VoluntarioResponse {
        id_voluntario: voluntario.id_voluntario,
        rol: voluntario.rol,
        estado: voluntario.estado,
        id_usuario: voluntario.id_usuario,
        id_campania: voluntario.id_campania,
    };

    Ok(Json(response))
}

/// Create new voluntario  
#[utoipa::path(
    post,
    path = "/voluntarios",
    request_body = CreateVoluntarioDto,
    responses(
        (status = 201, description = "Voluntario created successfully", body = VoluntarioResponse)
    ),
    tag = "voluntarios"
)]
pub async fn create_voluntario(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateVoluntarioDto>
) -> Result<Json<VoluntarioResponse>, (StatusCode, String)> {
    let new_voluntario = NewVoluntario {
        rol: payload.rol,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_campania: payload.id_campania,
    };

    let voluntario = state.voluntario_service.create(new_voluntario).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = VoluntarioResponse {
        id_voluntario: voluntario.id_voluntario,
        rol: voluntario.rol,
        estado: voluntario.estado,
        id_usuario: voluntario.id_usuario,
        id_campania: voluntario.id_campania,
    };

    Ok(Json(response))
}

/// Update voluntario by ID
#[utoipa::path(
    put,
    path = "/voluntarios/{id}",
    request_body = UpdateVoluntarioDto,
    responses(
        (status = 200, description = "Voluntario updated successfully", body = VoluntarioResponse),
        (status = 404, description = "Voluntario not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Voluntario database id")
    ),
    tag = "voluntarios"
)]
pub async fn update_voluntario(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateVoluntarioDto>
) -> Result<Json<VoluntarioResponse>, (StatusCode, String)> {
    let update_voluntario = UpdateVoluntario {
        rol: payload.rol,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_campania: payload.id_campania,
    };

    let voluntario = state.voluntario_service.update(id, update_voluntario).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = VoluntarioResponse {
        id_voluntario: voluntario.id_voluntario,
        rol: voluntario.rol,
        estado: voluntario.estado,
        id_usuario: voluntario.id_usuario,
        id_campania: voluntario.id_campania,
    };

    Ok(Json(response))
}

/// Delete voluntario by ID
#[utoipa::path(
    delete,
    path = "/voluntarios/{id}",
    responses(
        (status = 204, description = "Voluntario deleted successfully"),
        (status = 404, description = "Voluntario not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Voluntario database id")
    ),
    tag = "voluntarios"
)]
pub async fn delete_voluntario(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.voluntario_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

