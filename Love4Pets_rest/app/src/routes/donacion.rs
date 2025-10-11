use axum::{extract::{State, Path, Json}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use chrono::DateTime;
use crate::state::AppState;
use crate::dto::donacion_dto::{CreateDonacionDto, UpdateDonacionDto, DonacionResponse};
use domain::models::donacion::{NewDonacion, UpdateDonacion};

#[utoipa::path(
    get,
    path = "/donaciones",
    responses(
        (status = 200, description = "List of donaciones successfully retrieved", body = Vec<DonacionResponse>)
    ),
    tag = "donaciones"
)]
pub async fn get_donaciones(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<DonacionResponse>>, (StatusCode, String)> {
    let donaciones = state.donacion_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<DonacionResponse> = donaciones.into_iter().map(|d| DonacionResponse {
        id_donacion: d.id_donacion,
        monto: d.monto,
        fecha: d.fecha.map(|dt| dt.to_rfc3339()),
        id_usuario: d.id_usuario,
        id_causa_urgente: d.id_causa_urgente,
    }).collect();
    
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/donaciones/{id}",
    params(
        ("id" = Uuid, Path, description = "Donacion ID")
    ),
    responses(
        (status = 200, description = "Donacion found successfully", body = DonacionResponse),
        (status = 404, description = "Donacion not found")
    ),
    tag = "donaciones"
)]
pub async fn get_donacion_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<DonacionResponse>, (StatusCode, String)> {
    let donacion = state.donacion_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    match donacion {
        Some(d) => Ok(Json(DonacionResponse {
            id_donacion: d.id_donacion,
            monto: d.monto,
            fecha: d.fecha.map(|dt| dt.to_rfc3339()),
            id_usuario: d.id_usuario,
            id_causa_urgente: d.id_causa_urgente,
        })),
        None => Err((StatusCode::NOT_FOUND, "Donacion not found".to_string())),
    }
}

#[utoipa::path(
    post,
    path = "/donaciones",
    request_body = CreateDonacionDto,
    responses(
        (status = 201, description = "Donacion created successfully", body = DonacionResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "donaciones"
)]
pub async fn create_donacion(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateDonacionDto>
) -> Result<(StatusCode, Json<DonacionResponse>), (StatusCode, String)> {
    let fecha = if let Some(fecha_str) = payload.fecha {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid fecha format: {}", e)))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let new_donacion = NewDonacion {
        monto: payload.monto,
        fecha,
        id_usuario: payload.id_usuario,
        id_causa_urgente: payload.id_causa_urgente,
    };

    let donacion = state.donacion_service.create(new_donacion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = DonacionResponse {
        id_donacion: donacion.id_donacion,
        monto: donacion.monto,
        fecha: donacion.fecha.map(|dt| dt.to_rfc3339()),
        id_usuario: donacion.id_usuario,
        id_causa_urgente: donacion.id_causa_urgente,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    put,
    path = "/donaciones/{id}",
    params(
        ("id" = Uuid, Path, description = "Donacion ID")
    ),
    request_body = UpdateDonacionDto,
    responses(
        (status = 200, description = "Donacion updated successfully", body = DonacionResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "Donacion not found")
    ),
    tag = "donaciones"
)]
pub async fn update_donacion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateDonacionDto>
) -> Result<Json<DonacionResponse>, (StatusCode, String)> {
    let fecha = if let Some(fecha_str) = payload.fecha {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid fecha format: {}", e)))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let updated_donacion = UpdateDonacion {
        monto: payload.monto,
        fecha,
        id_usuario: payload.id_usuario,
        id_causa_urgente: payload.id_causa_urgente,
    };

    let donacion = state.donacion_service.update(id, updated_donacion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = DonacionResponse {
        id_donacion: donacion.id_donacion,
        monto: donacion.monto,
        fecha: donacion.fecha.map(|dt| dt.to_rfc3339()),
        id_usuario: donacion.id_usuario,
        id_causa_urgente: donacion.id_causa_urgente,
    };

    Ok(Json(response))
}

#[utoipa::path(
    delete,
    path = "/donaciones/{id}",
    params(
        ("id" = Uuid, Path, description = "Donacion ID")
    ),
    responses(
        (status = 204, description = "Donacion deleted successfully"),
        (status = 404, description = "Donacion not found")
    ),
    tag = "donaciones"
)]
pub async fn delete_donacion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.donacion_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "Donacion not found".to_string()))
    }
}
