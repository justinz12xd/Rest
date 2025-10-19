use axum::{extract::{State, Path, Json}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::supervisor_dto::{CreateSupervisorDto, UpdateSupervisorDto, SupervisorResponse};
use domain::models::supervisor::{NewSupervisor, UpdateSupervisor};

/// Get all supervisors
#[utoipa::path(
    get,
    path = "/supervisores",
    responses(
        (status = 200, description = "List of supervisors successfully retrieved", body = Vec<SupervisorResponse>)
    ),
    tag = "supervisores"
)]

pub async fn get_supervisors(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<SupervisorResponse>>, (StatusCode, String)> {
    let supervisors = state.supervisor_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<SupervisorResponse> = supervisors.into_iter().map(|s| SupervisorResponse {
        id_supervisor: s.id_supervisor,
        nombre: s.nombre,
        total_animales: s.total_animales,
        id_refugio: s.id_refugio,
        id_animal: s.id_animal,
    }).collect();
    
    Ok(Json(response))
}

/// Get supervisor by ID
#[utoipa::path(
    get,
    path = "/supervisores/{id}",
    params(
        ("id" = Uuid, Path, description = "Supervisor ID")
    ),
    responses(
        (status = 200, description = "Supervisor found successfully", body = SupervisorResponse),
        (status = 404, description = "Supervisor not found")
    ),
    tag = "supervisores"
)]

pub async fn get_supervisor_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<SupervisorResponse>, (StatusCode, String)> {
    let supervisor = state.supervisor_service.find_by_id(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response = SupervisorResponse {
        id_supervisor: supervisor.id_supervisor,
        nombre: supervisor.nombre,
        total_animales: supervisor.total_animales,
        id_refugio: supervisor.id_refugio,
        id_animal: supervisor.id_animal,
    };

    Ok(Json(response))
}

/// Create a new supervisor
#[utoipa::path(
    post,
    path = "/supervisores",
    request_body = CreateSupervisorDto,
    responses(
        (status = 201, description = "Supervisor created successfully", body = SupervisorResponse),
        (status = 500, description = "Internal server error")
    ),
    tag = "supervisores"
)]

pub async fn create_supervisor(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSupervisorDto>
) -> Result<(StatusCode, Json<SupervisorResponse>), (StatusCode, String)> {
    let new = NewSupervisor {
        nombre: payload.nombre,
        total_animales: payload.total_animales,
        id_refugio: payload.id_refugio,
        id_animal: payload.id_animal,
    };
    
    let created = state.supervisor_service.create(new).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response = SupervisorResponse {
        id_supervisor: created.id_supervisor,
        nombre: created.nombre,
        total_animales: created.total_animales,
        id_refugio: created.id_refugio,
        id_animal: created.id_animal,
    };
    
    Ok((StatusCode::CREATED, Json(response)))
}

/// Update a supervisor
#[utoipa::path(
    put,
    path = "/supervisores/{id}",
    params(
        ("id" = Uuid, Path, description = "Supervisor ID")
    ),
    request_body = UpdateSupervisorDto,
    responses(
        (status = 200, description = "Supervisor updated successfully", body = SupervisorResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "Supervisor not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "supervisores"
)]

pub async fn update_supervisor(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateSupervisorDto>
) -> Result<Json<SupervisorResponse>, (StatusCode, String)> {
    let update = UpdateSupervisor {
        nombre: payload.nombre,
        total_animales: payload.total_animales,
        id_refugio: payload.id_refugio,
        id_animal: payload.id_animal,
    };
    
    let updated = state.supervisor_service.update(id, update).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response = SupervisorResponse {
        id_supervisor: updated.id_supervisor,
        nombre: updated.nombre,
        total_animales: updated.total_animales,
        id_refugio: updated.id_refugio,
        id_animal: updated.id_animal,
    };
    
    Ok(Json(response))
}

/// Delete a supervisor
#[utoipa::path(
    delete,
    path = "/supervisores/{id}",
    params(
        ("id" = Uuid, Path, description = "Supervisor ID")
    ),
    responses(
        (status = 204, description = "Supervisor deleted successfully"),
        (status = 404, description = "Supervisor not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "supervisores"
)]
pub async fn delete_supervisor(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.supervisor_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(StatusCode::NO_CONTENT)
}