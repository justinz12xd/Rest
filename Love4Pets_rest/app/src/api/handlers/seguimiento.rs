use axum::{extract::{State, Path, Json}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::seguimiento_dto::{CreateSeguimientoDto, UpdateSeguimientoDto, SeguimientoResponse};
use domain::models::seguimiento::{NewSeguimiento, UpdateSeguimiento};

#[utoipa::path(
    get,
    path = "/seguimientos",
    responses(
        (status = 200, description = "List of seguimientos successfully retrieved", body = Vec<SeguimientoResponse>)
    ),
    tag = "seguimientos"
)]
pub async fn get_seguimientos(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<SeguimientoResponse>>, (StatusCode, String)> {
    let seguimientos = state.seguimiento_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<SeguimientoResponse> = seguimientos.into_iter().map(|s| SeguimientoResponse {
        id_seguimiento: s.id_seguimiento,
        observaciones: s.observaciones,
        fecha_seguimiento: s.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
        id_animal: s.id_animal,
        id_supervisor: s.id_supervisor,
    }).collect();
    
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/seguimientos/{id}",
    params(
        ("id" = Uuid, Path, description = "Seguimiento ID")
    ),
    responses(
        (status = 200, description = "Seguimiento found successfully", body = SeguimientoResponse),
        (status = 404, description = "Seguimiento not found")
    ),
    tag = "seguimientos"
)]
pub async fn get_seguimiento_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<SeguimientoResponse>, (StatusCode, String)> {
    let seguimiento = state.seguimiento_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    match seguimiento {
        Some(s) => Ok(Json(SeguimientoResponse {
            id_seguimiento: s.id_seguimiento,
            observaciones: s.observaciones,
            fecha_seguimiento: s.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
            id_animal: s.id_animal,
            id_supervisor: s.id_supervisor,
        })),
        None => Err((StatusCode::NOT_FOUND, "Seguimiento not found".to_string())),
    }
}

#[utoipa::path(
    post,
    path = "/seguimientos",
    request_body = CreateSeguimientoDto,
    responses(
        (status = 201, description = "Seguimiento created successfully", body = SeguimientoResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "seguimientos"
)]
pub async fn create_seguimiento(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSeguimientoDto>
) -> Result<(StatusCode, Json<SeguimientoResponse>), (StatusCode, String)> {
    let new_seguimiento = NewSeguimiento {
        observaciones: payload.observaciones,
        fecha_seguimiento: payload.fecha_seguimiento,
        id_animal: payload.id_animal,
        id_supervisor: payload.id_supervisor,
    };

    let seguimiento = state.seguimiento_service.create(new_seguimiento).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = SeguimientoResponse {
        id_seguimiento: seguimiento.id_seguimiento,
        observaciones: seguimiento.observaciones,
        fecha_seguimiento: seguimiento.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
        id_animal: seguimiento.id_animal,
        id_supervisor: seguimiento.id_supervisor,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    put,
    path = "/seguimientos/{id}",
    params(
        ("id" = Uuid, Path, description = "Seguimiento ID")
    ),
    request_body = UpdateSeguimientoDto,
    responses(
        (status = 200, description = "Seguimiento updated successfully", body = SeguimientoResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "Seguimiento not found")
    ),
    tag = "seguimientos"
)]
pub async fn update_seguimiento(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateSeguimientoDto>
) -> Result<Json<SeguimientoResponse>, (StatusCode, String)> {
    let updated_seguimiento = UpdateSeguimiento {
        observaciones: payload.observaciones,
        fecha_seguimiento: payload.fecha_seguimiento,
        id_animal: payload.id_animal,
        id_supervisor: payload.id_supervisor,
    };

    let updated = state.seguimiento_service.update(id, updated_seguimiento).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(SeguimientoResponse {
        id_seguimiento: updated.id_seguimiento,
        observaciones: updated.observaciones,
        fecha_seguimiento: updated.fecha_seguimiento.map(|dt| dt.to_rfc3339()),
        id_animal: updated.id_animal,
        id_supervisor: updated.id_supervisor,
    }))
}

#[utoipa::path(
    delete,
    path = "/seguimientos/{id}",
    params(
        ("id" = Uuid, Path, description = "Seguimiento ID")
    ),
    responses(
        (status = 204, description = "Seguimiento deleted successfully"),
        (status = 404, description = "Seguimiento not found")
    ),
    tag = "seguimientos"
)]
pub async fn delete_seguimiento(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.seguimiento_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "Seguimiento not found".to_string()))
    }
}
