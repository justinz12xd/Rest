use axum::{extract::{State, Path, Json, Query}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use chrono::DateTime;
use serde::Deserialize;
use crate::state::AppState;
use crate::dto::pago_dto::{CreatePagoDto, UpdatePagoDto, PagoResponse, InitPaymentRequest, InitPaymentResponse};
use domain::models::pago::{NewPago, UpdatePago};

#[derive(Deserialize)]
pub struct PaginationQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

// Helper function to convert Pago to PagoResponse
fn to_response(p: domain::models::pago::Pago) -> PagoResponse {
    PagoResponse {
        id_pago: p.id_pago,
        monto: p.monto,
        metodo_pago: p.metodo_pago,
        estado_pago: p.estado_pago,
        stripe_payment_intent_id: p.stripe_payment_intent_id,
        stripe_charge_id: p.stripe_charge_id,
        fecha_pago_completado: p.fecha_pago_completado.map(|dt| dt.to_rfc3339()),
        error_pago: p.error_pago,
        created_at: p.created_at.map(|dt| dt.to_rfc3339()),
        id_donacion: p.id_donacion,
    }
}

#[utoipa::path(
    get,
    path = "/pagos/{id}",
    params(
        ("id" = Uuid, Path, description = "Pago ID")
    ),
    responses(
        (status = 200, description = "Pago found successfully", body = PagoResponse),
        (status = 404, description = "Pago not found")
    ),
    tag = "pagos"
)]
pub async fn get_pago_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<PagoResponse>, (StatusCode, String)> {
    let pago = state.pago_service.get_pago(id).await
        .map_err(|e| match e {
            application::error::AppError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        })?;
    
    Ok(Json(to_response(pago)))
}

#[utoipa::path(
    post,
    path = "/pagos/init",
    request_body = InitPaymentRequest,
    responses(
        (status = 201, description = "Payment intent created successfully", body = InitPaymentResponse),
        (status = 400, description = "Invalid input"),
        (status = 500, description = "Stripe error or server error")
    ),
    tag = "pagos"
)]
pub async fn init_payment(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<InitPaymentRequest>
) -> Result<(StatusCode, Json<InitPaymentResponse>), (StatusCode, String)> {
    // Validar el monto
    if payload.amount <= 0.0 {
        return Err((StatusCode::BAD_REQUEST, "Amount must be greater than 0".to_string()));
    }

    // Crear PaymentIntent en Stripe
    let client_secret = state.stripe_client
        .create_payment_intent(
            payload.amount,
            &payload.currency,
            payload.description.as_deref(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Stripe error: {}", e)))?;

    // Extraer payment_intent_id del client_secret
    // El client_secret tiene formato: "pi_xxxxx_secret_yyyyy"
    let payment_intent_id = client_secret
        .split("_secret_")
        .next()
        .unwrap_or(&client_secret)
        .to_string();

    // Crear registro de pago en la base de datos
    let new_pago = NewPago {
        monto: payload.amount,
        metodo_pago: "stripe".to_string(),
        estado_pago: Some("pending".to_string()),
        stripe_payment_intent_id: Some(payment_intent_id.clone()),
        stripe_charge_id: None,
        fecha_pago_completado: None,
        error_pago: None,
        created_at: None,
        id_donacion: payload.id_donacion,
    };

    let pago = state.pago_service.create_pago(new_pago).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?;

    let response = InitPaymentResponse {
        client_secret,
        payment_intent_id,
        id_pago: pago.id_pago,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    post,
    path = "/pagos",
    request_body = CreatePagoDto,
    responses(
        (status = 201, description = "Pago created successfully", body = PagoResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "pagos"
)]
pub async fn create_pago(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreatePagoDto>
) -> Result<(StatusCode, Json<PagoResponse>), (StatusCode, String)> {
    let fecha_pago_completado = if let Some(fecha_str) = payload.fecha_pago_completado {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid fecha_pago_completado format: {}. Use RFC3339 format like '2025-10-14T15:30:00Z' or omit the field", e)))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let created_at = if let Some(created_str) = payload.created_at {
        Some(DateTime::parse_from_rfc3339(&created_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid created_at format: {}. Use RFC3339 format like '2025-10-14T15:30:00Z' or omit the field", e)))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let new_pago = NewPago {
        monto: payload.monto,
        metodo_pago: payload.metodo_pago,
        estado_pago: payload.estado_pago,
        stripe_payment_intent_id: payload.stripe_payment_intent_id,
        stripe_charge_id: payload.stripe_charge_id,
        fecha_pago_completado,
        error_pago: payload.error_pago,
        created_at,
        id_donacion: payload.id_donacion,
    };

    let pago = state.pago_service.create_pago(new_pago).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(to_response(pago))))
}

#[utoipa::path(
    put,
    path = "/pagos/{id}",
    params(
        ("id" = Uuid, Path, description = "Pago ID")
    ),
    request_body = UpdatePagoDto,
    responses(
        (status = 200, description = "Pago updated successfully", body = PagoResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "Pago not found")
    ),
    tag = "pagos"
)]
pub async fn update_pago(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePagoDto>
) -> Result<Json<PagoResponse>, (StatusCode, String)> {
    let fecha_pago_completado = if let Some(fecha_str) = payload.fecha_pago_completado {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid fecha_pago_completado format: {}. Use RFC3339 format like '2025-10-14T15:30:00Z' or omit the field", e)))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let created_at = if let Some(created_str) = payload.created_at {
        Some(DateTime::parse_from_rfc3339(&created_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid created_at format: {}. Use RFC3339 format like '2025-10-14T15:30:00Z' or omit the field", e)))?
            .with_timezone(&chrono::Utc))
    } else {
        None
    };

    let updated_pago = UpdatePago {
        monto: payload.monto,
        metodo_pago: payload.metodo_pago,
        estado_pago: payload.estado_pago,
        stripe_payment_intent_id: payload.stripe_payment_intent_id,
        stripe_charge_id: payload.stripe_charge_id,
        fecha_pago_completado,
        error_pago: payload.error_pago,
        created_at,
        id_donacion: payload.id_donacion,
    };

    let pago = state.pago_service.update_pago(id, updated_pago).await
        .map_err(|e| match e {
            application::error::AppError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        })?;

    Ok(Json(to_response(pago)))
}

#[utoipa::path(
    delete,
    path = "/pagos/{id}",
    params(
        ("id" = Uuid, Path, description = "Pago ID")
    ),
    responses(
        (status = 204, description = "Pago deleted successfully"),
        (status = 404, description = "Pago not found")
    ),
    tag = "pagos"
)]
pub async fn delete_pago(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.pago_service.delete_pago(id).await
        .map_err(|e| match e {
            application::error::AppError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        })?;
    
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/pagos",
    params(
        ("limit" = Option<i64>, Query, description = "Number of pagos to return (default: 50)"),
        ("offset" = Option<i64>, Query, description = "Number of pagos to skip (default: 0)")
    ),
    responses(
        (status = 200, description = "List of pagos retrieved successfully", body = Vec<PagoResponse>),
        (status = 500, description = "Internal server error")
    ),
    tag = "pagos"
)]
pub async fn list_pagos(
    State(state): State<Arc<AppState>>,
    Query(query): Query<PaginationQuery>
) -> Result<Json<Vec<PagoResponse>>, (StatusCode, String)> {
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);
    
    let pagos = state.pago_service.list_pagos(limit, offset).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let responses: Vec<PagoResponse> = pagos
        .into_iter()
        .map(to_response)
        .collect();
    
    Ok(Json(responses))
}

#[utoipa::path(
    get,
    path = "/pagos/donacion/{donacion_id}",
    params(
        ("donacion_id" = Uuid, Path, description = "Donacion ID")
    ),
    responses(
        (status = 200, description = "Pagos for donacion retrieved successfully", body = Vec<PagoResponse>),
        (status = 500, description = "Internal server error")
    ),
    tag = "pagos"
)]
pub async fn get_pagos_by_donacion(
    State(state): State<Arc<AppState>>,
    Path(donacion_id): Path<Uuid>
) -> Result<Json<Vec<PagoResponse>>, (StatusCode, String)> {
    let pagos = state.pago_service.get_pagos_by_donacion(donacion_id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let responses: Vec<PagoResponse> = pagos
        .into_iter()
        .map(to_response)
        .collect();
    
    Ok(Json(responses))
}
