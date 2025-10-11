use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::tipo_campania_dto::{CreateTipoCampaniaDto, UpdateTipoCampaniaDto, TipoCampaniaResponse};
use domain::models::tipo_campania::{NewTipoCampania, UpdateTipoCampania};

/// Get all tipo_campanias
#[utoipa::path(
    get,
    path = "/tipo_campanias",
    responses(
        (status = 200, description = "List of tipo_campanias successfully retrieved", body = Vec<TipoCampaniaResponse>)
    ),
    tag = "tipo_campanias"
)]  

pub async fn get_tipo_campanias(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<TipoCampaniaResponse>>, (StatusCode, String)> {
    let tipo_campanias = state.tipo_campania_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<TipoCampaniaResponse> = tipo_campanias.into_iter().map(|tc| TipoCampaniaResponse {
        id_tipo_campania: tc.id_tipo_campania,
        nombre: tc.nombre,
        descripcion: tc.descripcion,
    }).collect();

    Ok(Json(response))
}

/// Get tipo_campania by ID
#[utoipa::path(
    get,
    path = "/tipo_campanias/{id}",
    params(
        ("id" = Uuid, Path, description = "TipoCampania ID")
    ),
    responses(
        (status = 200, description = "TipoCampania found successfully", body = TipoCampaniaResponse),
        (status = 404, description = "TipoCampania not found")
    ),
    tag = "tipo_campanias"
)]

pub async fn get_tipo_campania_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<TipoCampaniaResponse>, (StatusCode, String)> {
    let tipo_campania = state.tipo_campania_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    match tipo_campania {
        Some(tc) => Ok(Json(TipoCampaniaResponse {
            id_tipo_campania: tc.id_tipo_campania,
            nombre: tc.nombre,
            descripcion: tc.descripcion,
        })),
        None => Err((StatusCode::NOT_FOUND, "TipoCampania not found".to_string())),
    }
}

/// Create a new tipo_campania
#[utoipa::path(
    post,
    path = "/tipo_campanias",
    request_body = CreateTipoCampaniaDto,
    responses(
        (status = 201, description = "TipoCampania created successfully", body = TipoCampaniaResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "tipo_campanias"
)]

pub async fn create_tipo_campania(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTipoCampaniaDto>
) -> Result<(StatusCode, Json<TipoCampaniaResponse>), (StatusCode, String)> {
    let new_tipo_campania = NewTipoCampania {
        nombre: payload.nombre,
        descripcion: payload.descripcion,
    };

    let tipo_campania = state.tipo_campania_service.create(new_tipo_campania).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = TipoCampaniaResponse {
        id_tipo_campania: tipo_campania.id_tipo_campania,
        nombre: tipo_campania.nombre,
        descripcion: tipo_campania.descripcion,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

/// Update an existing tipo_campania
#[utoipa::path(
    put,
    path = "/tipo_campanias/{id}",
    params(
        ("id" = Uuid, Path, description = "TipoCampania ID")
    ),
    request_body = UpdateTipoCampaniaDto,
    responses(
        (status = 200, description = "TipoCampania updated successfully", body = TipoCampaniaResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "TipoCampania not found")
    ),
    tag = "tipo_campanias"
)]

pub async fn update_tipo_campania(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTipoCampaniaDto>
) -> Result<Json<TipoCampaniaResponse>, (StatusCode, String)> {
    let updated_tipo_campania = UpdateTipoCampania {
        nombre: payload.nombre,
        descripcion: payload.descripcion,
    };

    let updated = state.tipo_campania_service.update(id, updated_tipo_campania).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(TipoCampaniaResponse {
        id_tipo_campania: updated.id_tipo_campania,
        nombre: updated.nombre,
        descripcion: updated.descripcion,
    }))
}

/// delete tipo_campania
#[utoipa::path(
    delete,
    path = "/tipo_campanias/{id}",
    params(
        ("id" = Uuid, Path, description = "TipoCampania ID")
    ),
    responses(
        (status = 204, description = "TipoCampania deleted successfully"),
        (status = 404, description = "TipoCampania not found")
    ),
    tag = "tipo_campanias"
)]

pub async fn delete_tipo_campania(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.tipo_campania_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "TipoCampania not found".to_string()))
    }

}

