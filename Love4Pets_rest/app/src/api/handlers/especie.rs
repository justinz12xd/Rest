use axum::{
    extract::{State, Path, Json},
    http::StatusCode,
};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::especie_dto::{CreateEspecieDto, UpdateEspecieDto, EspecieResponse};
use domain::models::especie::{NewEspecie, UpdateEspecie};


/// Get all especies
#[utoipa::path(
    get,
    path = "/especies",
    responses(
        (status = 200, description = "List of especies successfully retrieved", body = Vec<EspecieResponse>)
    ),
    tag = "especies"
)]

pub async fn get_especies(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<EspecieResponse>>, (StatusCode, String)> {
    let especies = state.especie_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<EspecieResponse> = especies.into_iter().map(|e| EspecieResponse {
        id_especie: e.id_especie,
        nombre: e.nombre,
    }).collect();
    
    Ok(Json(response))
}

/// Get especie by ID
#[utoipa::path(
    get,
    path = "/especies/{id}",
    params(
        ("id" = Uuid, Path, description = "Especie ID")
    ),
    responses(
        (status = 200, description = "Especie found successfully", body = EspecieResponse),
        (status = 404, description = "Especie not found")
    ),
    tag = "especies"
)]
pub async fn get_especie_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<EspecieResponse>, (StatusCode, String)> {
    let especie = state.especie_service.find_by_id(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = EspecieResponse {
        id_especie: especie.id_especie,
        nombre: especie.nombre,
    };

    Ok(Json(response))
}

/// Create a new especie
#[utoipa::path(
    post,
    path = "/especies",
    request_body = CreateEspecieDto,
    responses(
        (status = 201, description = "Especie created successfully", body = EspecieResponse),
        (status = 500, description = "Internal server error")
    ),
    tag = "especies"
)]

pub async fn create_especie(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateEspecieDto>
) -> Result<(StatusCode, Json<EspecieResponse>), (StatusCode, String)> {
    let new = NewEspecie {
        nombre: payload.nombre,
    };
    let created = state.especie_service.create(new).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response = EspecieResponse {
        id_especie: created.id_especie,
        nombre: created.nombre,
    };
    
    Ok((StatusCode::CREATED, Json(response)))
}

/// Update an existing especie
#[utoipa::path(
    put,
    path = "/especies/{id}",
    params(
        ("id" = Uuid, Path, description = "Especie ID")
    ),
    request_body = UpdateEspecieDto,
    responses(
        (status = 200, description = "Especie updated successfully", body = EspecieResponse),
        (status = 404, description = "Especie not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "especies"
)]
pub async fn update_especie(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateEspecieDto>
) -> Result<Json<EspecieResponse>, (StatusCode, String)> {
    let update_especie = UpdateEspecie {
        nombre: payload.nombre,
    };
    
    let updated = state.especie_service.update(id, update_especie).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = EspecieResponse {
        id_especie: updated.id_especie,
        nombre: updated.nombre,
    };

    Ok(Json(response))
}

/// Delete an especie
#[utoipa::path(
    delete,
    path = "/especies/{id}",
    params(
        ("id" = Uuid, Path, description = "Especie ID")
    ),
    responses(
        (status = 204, description = "Especie deleted successfully"),
        (status = 404, description = "Especie not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "especies"
)]
pub async fn delete_especie(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.especie_service.delete(id).await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
