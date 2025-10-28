use axum::{extract::{State, Path}, Json, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::adopcion_dto::{CreateAdopcionDto, UpdateAdopcionDto, AdopcionResponse};
use domain::models::adopcion::{NewAdopcion, UpdateAdopcion};


/// Get all adopciones
#[utoipa::path(
    get,
    path = "/adopciones",
    responses(
        (status = 200, description = "List of adopciones successfully retrieved", body = Vec<AdopcionResponse>)
    ),
    tag = "adopciones"
)]
pub async fn list_adopciones(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<AdopcionResponse>>, (StatusCode, String)> {
    let adopciones = state.adopcion_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<AdopcionResponse> = adopciones.into_iter().map(|a| AdopcionResponse {
        id_adopcion: a.id_adopcion,
        fecha_adopcion: a.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: a.estado,
        id_publicacion: a.id_publicacion.unwrap_or_default(),
        id_usuario: a.id_usuario.unwrap_or_default(),
        nombre_solicitante: None,  // TODO: Agregar cuando se actualice el modelo
        email_solicitante: None,
        telefono_solicitante: None,
        direccion_solicitante: None,
        mensaje: None,
    }).collect();
    
    Ok(Json(response))
}

/// Get adopcion by ID
#[utoipa::path(
    get,
    path = "/adopciones/{id}",
    responses(
        (status = 200, description = "Adopcion found successfully", body = AdopcionResponse),
        (status = 404, description = "Adopcion not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Adopcion database id")
    ),
    tag = "adopciones"
)]
pub async fn get_adopcion_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    let adopcion = state.adopcion_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = AdopcionResponse {
        id_adopcion: adopcion.id_adopcion,
        fecha_adopcion: adopcion.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: adopcion.estado,
        id_publicacion: adopcion.id_publicacion.unwrap_or_default(),
        id_usuario: adopcion.id_usuario.unwrap_or_default(),
        nombre_solicitante: None,  // TODO: Agregar cuando se actualice el modelo
        email_solicitante: None,
        telefono_solicitante: None,
        direccion_solicitante: None,
        mensaje: None,
    };

    Ok(Json(response))
}

/// Create new adopcion  
#[utoipa::path(
    post,
    path = "/adopciones",
    request_body = CreateAdopcionDto,
    responses(
        (status = 201, description = "Adopcion created successfully", body = AdopcionResponse)
    ),
    tag = "adopciones"
)]
pub async fn create_adopcion(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateAdopcionDto>
) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    use chrono::{DateTime, Utc};
    
    let fecha_adopcion = if let Some(fecha_str) = payload.fecha_adopcion {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid date format: {}", e)))?
            .with_timezone(&Utc))
    } else {
        None
    };
    
    let new_adopcion = NewAdopcion {
        fecha_adopcion,
        estado: payload.estado,
        id_usuario: Some(payload.id_usuario),
        id_publicacion: Some(payload.id_publicacion),
        nombre_solicitante: payload.nombre_solicitante,
        email_solicitante: payload.email_solicitante,
        telefono_solicitante: payload.telefono_solicitante,
        direccion_solicitante: payload.direccion_solicitante,
        mensaje: payload.mensaje,
    };

    let adopcion = state.adopcion_service.create(new_adopcion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Enviar notificación webhook (no bloqueante)
    let webhook_client = state.webhook_client.clone();
    let adopcion_clone = adopcion.clone();
    tokio::spawn(async move {
        let _ = webhook_client.notify_adoption_created(
            &adopcion_clone.id_adopcion.to_string(),
            "Usuario", // Aquí podrías obtener el nombre del usuario si lo necesitas
            &adopcion_clone.id_publicacion.unwrap_or_default().to_string(),
        ).await;
    });

    let response = AdopcionResponse {
        id_adopcion: adopcion.id_adopcion,
        fecha_adopcion: adopcion.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: adopcion.estado,
        id_publicacion: adopcion.id_publicacion.unwrap_or_default(),
        id_usuario: adopcion.id_usuario.unwrap_or_default(),
        nombre_solicitante: adopcion.nombre_solicitante,
        email_solicitante: adopcion.email_solicitante,
        telefono_solicitante: adopcion.telefono_solicitante,
        direccion_solicitante: adopcion.direccion_solicitante,
        mensaje: adopcion.mensaje,
    };

    Ok(Json(response))
}

/// Update adopcion by ID
#[utoipa::path(
    put,
    path = "/adopciones/{id}",
    request_body = UpdateAdopcionDto,
    responses(
        (status = 200, description = "Adopcion updated successfully", body = AdopcionResponse),
        (status = 404, description = "Adopcion not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Adopcion database id")
    ),
    tag = "adopciones"
)]
pub async fn update_adopcion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateAdopcionDto>
) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    use chrono::{DateTime, Utc};
    
    let fecha_adopcion = if let Some(fecha_str) = payload.fecha_adopcion {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid date format: {}", e)))?
            .with_timezone(&Utc))
    } else {
        None
    };
    
    let update_adopcion = UpdateAdopcion {
        fecha_adopcion,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_publicacion: payload.id_publicacion,
        nombre_solicitante: payload.nombre_solicitante,
        email_solicitante: payload.email_solicitante,
        telefono_solicitante: payload.telefono_solicitante,
        direccion_solicitante: payload.direccion_solicitante,
        mensaje: payload.mensaje,
    };

    let adopcion = state.adopcion_service.update(id, update_adopcion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = AdopcionResponse {
        id_adopcion: adopcion.id_adopcion,
        fecha_adopcion: adopcion.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: adopcion.estado,
        id_publicacion: adopcion.id_publicacion.unwrap_or_default(),
        id_usuario: adopcion.id_usuario.unwrap_or_default(),
        nombre_solicitante: adopcion.nombre_solicitante,
        email_solicitante: adopcion.email_solicitante,
        telefono_solicitante: adopcion.telefono_solicitante,
        direccion_solicitante: adopcion.direccion_solicitante,
        mensaje: adopcion.mensaje,
    };
        mensaje: None,
    };

    Ok(Json(response))
}

/// Delete adopcion by ID
#[utoipa::path(
    delete,
    path = "/adopciones/{id}",
    responses(
        (status = 204, description = "Adopcion deleted successfully"),
        (status = 404, description = "Adopcion not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Adopcion database id")
    ),
    tag = "adopciones"
)]
pub async fn delete_adopcion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.adopcion_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
