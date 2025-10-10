use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::refugio_dto::{CreateRefugioDto, UpdateRefugioDto, RefugioResponse};
use domain::models::refugio::{NewRefugio, UpdateRefugio};

/// Get all refugios
#[utoipa::path(
    get,
    path = "/refugios",
    responses(
        (status = 200, description = "List of refugios successfully retrieved", body = Vec<RefugioResponse>)
    ),
    tag = "refugios"
)]
pub async fn get_refugios(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<RefugioResponse>>, (StatusCode, String)> {
    let refugios = state.refugio_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<RefugioResponse> = refugios.into_iter().map(|r| RefugioResponse {
        id_refugio: r.id_refugio,
        nombre: r.nombre,
        direccion: r.direccion,
        telefono: r.telefono,
        descripcion: r.descripcion,
    }).collect();

    Ok(Json(response))
}

/// Get refugio by ID
#[utoipa::path(
    get,
    path = "/refugios/{id}",
    params(
        ("id" = Uuid, Path, description = "Refugio ID")
    ),
    responses(
        (status = 200, description = "Refugio found successfully", body = RefugioResponse),
        (status = 404, description = "Refugio not found")
    ),
    tag = "refugios"
)]
pub async fn get_refugio_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<RefugioResponse>, (StatusCode, String)> {
    let refugio = state.refugio_service.find_by_id(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    }))
}

/// Create new refugio
#[utoipa::path(
    post,
    path = "/refugios",
    request_body = CreateRefugioDto,
    responses(
        (status = 201, description = "Refugio created successfully", body = RefugioResponse)
    ),
    tag = "refugios"
)]
pub async fn create_refugio(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateRefugioDto>
) -> Result<(StatusCode, Json<RefugioResponse>), (StatusCode, String)> {
    let new_refugio = NewRefugio {
        nombre: payload.nombre,
        direccion: payload.direccion,
        telefono: payload.telefono,
        descripcion: payload.descripcion,
    };

    let refugio = state.refugio_service.create(new_refugio).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    };

    Ok((StatusCode::CREATED, Json(response)))
}
/// Update refugio by ID
#[utoipa::path(
    put,
    path = "/refugios/{id}",
    request_body = UpdateRefugioDto,
    params(
        ("id" = Uuid, Path, description = "Refugio ID")
    ),
    responses(
        (status = 200, description = "Refugio updated successfully", body = RefugioResponse),
        (status = 404, description = "Refugio not found")
    ),
    tag = "refugios"
)]
pub async fn update_refugio(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateRefugioDto>
) -> Result<Json<RefugioResponse>, (StatusCode, String)> {
    let update_refugio = UpdateRefugio {
        nombre: payload.nombre,
        direccion: payload.direccion,
        telefono: Some(payload.telefono),
        descripcion: payload.descripcion,
    };

    let refugio = state.refugio_service.update(id, update_refugio).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    };
    Ok(Json(response))
}
/// Delete refugio by ID
#[utoipa::path(
    delete,
    path = "/refugios/{id}",
    params(
        ("id" = Uuid, Path, description = "Refugio ID")
    ),
    responses(
        (status = 204, description = "Refugio deleted successfully"),
        (status = 404, description = "Refugio not found")
    ),
    tag = "refugios"
)]
pub async fn delete_refugio(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.refugio_service.delete(id).await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
