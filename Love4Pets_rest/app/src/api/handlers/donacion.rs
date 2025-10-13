use axum::{extract::{State, Path, Json}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use chrono::DateTime;
use crate::state::AppState;
use crate::dto::donacion_dto::{CreateDonacionDto, UpdateDonacionDto, DonacionResponse};
use domain::models::donacion::{NewDonacion, UpdateDonacion, MetodoPago};

// Helper function to convert Donacion to DonacionResponse
fn to_response(d: domain::models::donacion::Donacion) -> DonacionResponse {
    DonacionResponse {
        id_donacion: d.id_donacion,
        monto: d.monto,
        fecha: d.fecha.map(|dt| dt.to_rfc3339()),
        id_usuario: d.id_usuario,
        id_causa_urgente: d.id_causa_urgente,
        metodo_pago: format!("{:?}", d.metodo_pago),
        estado_pago: format!("{:?}", d.estado_pago),
        stripe_payment_intent_id: d.stripe_payment_intent_id,
        stripe_charge_id: d.stripe_charge_id,
        fecha_pago_completado: d.fecha_pago_completado.map(|dt| dt.to_rfc3339()),
        error_pago: d.error_pago,
    }
}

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
    
    let response: Vec<DonacionResponse> = donaciones.into_iter().map(to_response).collect();
    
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
        Some(d) => Ok(Json(to_response(d))),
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

    let metodo_pago = payload.metodo_pago
        .and_then(|s| if s == "Stripe" { Some(MetodoPago::Stripe) } else { None });

    let new_donacion = NewDonacion {
        monto: payload.monto,
        fecha,
        id_usuario: payload.id_usuario,
        id_causa_urgente: payload.id_causa_urgente,
        metodo_pago,
    };

    let donacion = state.donacion_service.create(new_donacion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(to_response(donacion))))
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
        estado_pago: None,
        stripe_payment_intent_id: None,
        stripe_charge_id: None,
        fecha_pago_completado: None,
        error_pago: None,
    };

    let donacion = state.donacion_service.update(id, updated_donacion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(to_response(donacion)))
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
