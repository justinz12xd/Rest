use crate::dto::causa_urgente_dto::{CausaUrgenteResponse, CreateCausaUrgenteDto, UpdateCausaUrgenteDto};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use std::sync::Arc;
use uuid::Uuid;

/// Obtener todas las causas urgentes
#[utoipa::path(
    get,
    path = "/causas_urgentes",
    tag = "causas_urgentes",
    responses(
        (status = 200, description = "Lista de causas urgentes", body = Vec<CausaUrgenteResponse>),
        (status = 500, description = "Error interno del servidor")
    )
)]
pub async fn get_causas_urgentes(
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.causa_urgente_service.list().await {
        Ok(causas) => {
            let response: Vec<CausaUrgenteResponse> = causas.into_iter().map(|c| c.into()).collect();
            Ok(Json(response))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Obtener una causa urgente por ID
#[utoipa::path(
    get,
    path = "/causas_urgentes/{id}",
    tag = "causas_urgentes",
    params(
        ("id" = Uuid, Path, description = "ID de la causa urgente")
    ),
    responses(
        (status = 200, description = "Causa urgente encontrada", body = CausaUrgenteResponse),
        (status = 404, description = "Causa urgente no encontrada"),
        (status = 500, description = "Error interno del servidor")
    )
)]
pub async fn get_causa_urgente_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.causa_urgente_service.find_by_id(id).await {
        Ok(causa) => {
            let response: CausaUrgenteResponse = causa.into();
            Ok(Json(response))
        }
        Err(application::error::AppError::NotFound(_)) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Crear una nueva causa urgente
#[utoipa::path(
    post,
    path = "/causas_urgentes",
    tag = "causas_urgentes",
    request_body = CreateCausaUrgenteDto,
    responses(
        (status = 201, description = "Causa urgente creada exitosamente", body = CausaUrgenteResponse),
        (status = 400, description = "Datos de entrada inválidos"),
        (status = 500, description = "Error interno del servidor")
    )
)]
pub async fn create_causa_urgente(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateCausaUrgenteDto>,
) -> Result<impl IntoResponse, StatusCode> {
    let new_causa = payload.into();
    match state.causa_urgente_service.create(new_causa).await {
        Ok(causa) => {
            let response: CausaUrgenteResponse = causa.into();
            
            // 🔔 Enviar notificación WebSocket a todos los usuarios conectados
            let notifier = state.websocket_notifier.clone();
            let response_clone = response.clone();
            tokio::spawn(async move {
                notifier.notify_causa_urgente_created(&response_clone).await;
            });
            
            Ok((StatusCode::CREATED, Json(response)))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Actualizar una causa urgente existente
#[utoipa::path(
    put,
    path = "/causas_urgentes/{id}",
    tag = "causas_urgentes",
    params(
        ("id" = Uuid, Path, description = "ID de la causa urgente")
    ),
    request_body = UpdateCausaUrgenteDto,
    responses(
        (status = 200, description = "Causa urgente actualizada exitosamente", body = CausaUrgenteResponse),
        (status = 404, description = "Causa urgente no encontrada"),
        (status = 400, description = "Datos de entrada inválidos"),
        (status = 500, description = "Error interno del servidor")
    )
)]
pub async fn update_causa_urgente(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCausaUrgenteDto>,
) -> Result<impl IntoResponse, StatusCode> {
    let update_causa = payload.into();
    match state.causa_urgente_service.update(id, update_causa).await {
        Ok(causa) => {
            let response: CausaUrgenteResponse = causa.into();
            
            // 🔔 Enviar notificación WebSocket
            let notifier = state.websocket_notifier.clone();
            let response_clone = response.clone();
            tokio::spawn(async move {
                notifier.notify_causa_urgente_updated(&response_clone).await;
            });
            
            Ok(Json(response))
        }
        Err(application::error::AppError::NotFound(_)) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Eliminar una causa urgente
#[utoipa::path(
    delete,
    path = "/causas_urgentes/{id}",
    tag = "causas_urgentes",
    params(
        ("id" = Uuid, Path, description = "ID de la causa urgente")
    ),
    responses(
        (status = 204, description = "Causa urgente eliminada exitosamente"),
        (status = 404, description = "Causa urgente no encontrada"),
        (status = 500, description = "Error interno del servidor")
    )
)]
pub async fn delete_causa_urgente(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.causa_urgente_service.delete(id).await {
        Ok(_) => {
            // 🔔 Enviar notificación WebSocket
            let notifier = state.websocket_notifier.clone();
            tokio::spawn(async move {
                notifier.notify_causa_urgente_deleted(id).await;
            });
            
            Ok(StatusCode::NO_CONTENT)
        }
        Err(application::error::AppError::NotFound(_)) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
