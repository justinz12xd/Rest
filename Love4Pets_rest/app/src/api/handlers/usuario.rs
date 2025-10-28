use axum::{extract::{State, Path, Json}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::usuario_dto::{CreateUsuarioDto, UpdateUsuarioDto, UsuarioResponse};
use domain::models::usuario::{ NewUsuario, UpdateUsuario};

#[utoipa::path(
    get,
    path = "/usuarios",
    responses(
        (status = 200, description = "List of usuarios successfully retrieved", body = Vec<UsuarioResponse>)
    ),
    tag = "usuarios"
)]
pub async fn get_usuarios(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<UsuarioResponse>>, (StatusCode, String)> {
    let usuarios = state.usuario_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<UsuarioResponse> = usuarios.into_iter().map(|u| UsuarioResponse {
        id_usuario: u.id_usuario,
        nombre: u.nombre,
        email: u.email,
        contrasenia: u.contrasenia,
        telefono: u.telefono,
        direccion: u.direccion,
        fecha_registro: u.fecha_registro.map(|dt| dt.to_rfc3339()),
        rol: None,  // TODO: Agregar cuando se actualice el modelo
        id_refugio: None,  // TODO: Agregar cuando se actualice el modelo
    }).collect();
    
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/usuarios/{id}",
    params(
        ("id" = Uuid, Path, description = "Usuario ID")
    ),
    responses(
        (status = 200, description = "Usuario found successfully", body = UsuarioResponse),
        (status = 404, description = "Usuario not found")
    ),
    tag = "usuarios"
)]
pub async fn get_usuario_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<UsuarioResponse>, (StatusCode, String)> {
    let usuario = state.usuario_service.find_by_id(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = UsuarioResponse {
        id_usuario: usuario.id_usuario,
        nombre: usuario.nombre,
        email: usuario.email,
        contrasenia: usuario.contrasenia,
        telefono: usuario.telefono,
        direccion: usuario.direccion,
        fecha_registro: usuario.fecha_registro.map(|dt| dt.to_rfc3339()),
        rol: None,  // TODO: Agregar cuando se actualice el modelo
        id_refugio: None,  // TODO: Agregar cuando se actualice el modelo
    };

    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/usuarios",
    request_body = CreateUsuarioDto,
    responses(
        (status = 201, description = "Usuario created successfully", body = UsuarioResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "usuarios"
)]
pub async fn create_usuario(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUsuarioDto>
) -> Result<(StatusCode, Json<UsuarioResponse>), (StatusCode, String)> {
    let new_usuario = NewUsuario {
        nombre: payload.nombre,
        email: payload.email,
        contrasenia: payload.contrasenia,
        telefono: payload.telefono,
        direccion: payload.direccion,
        rol: Some("normal".to_string()),
        id_refugio: None,
    };

    let usuario = state.usuario_service.create(new_usuario).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = UsuarioResponse {
        id_usuario: usuario.id_usuario,
        nombre: usuario.nombre,
        email: usuario.email,
        contrasenia: usuario.contrasenia,
        telefono: usuario.telefono,
        direccion: usuario.direccion,
        fecha_registro: usuario.fecha_registro.map(|dt| dt.to_rfc3339()),
        rol: None,  // TODO: Agregar cuando se actualice el modelo
        id_refugio: None,  // TODO: Agregar cuando se actualice el modelo
    };

    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    put,
    path = "/usuarios/{id}",
    params(
        ("id" = Uuid, Path, description = "Usuario ID")
    ),
    request_body = UpdateUsuarioDto,
    responses(
        (status = 200, description = "Usuario updated successfully", body = UsuarioResponse),
        (status = 400, description = "Invalid input"),
        (status = 404, description = "Usuario not found")
    ),
    tag = "usuarios"
)]
pub async fn update_usuario(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUsuarioDto>
) -> Result<Json<UsuarioResponse>, (StatusCode, String)> {
    let updated_usuario = UpdateUsuario {
        nombre: payload.nombre,
        email: payload.email,
        contrasenia: payload.contrasenia,
        telefono: payload.telefono,
        direccion: payload.direccion,
        fecha_registro: payload.fecha_registro,
    };

    let usuario = state.usuario_service.update(id, updated_usuario).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = UsuarioResponse {
        id_usuario: usuario.id_usuario,
        nombre: usuario.nombre,
        email: usuario.email,
        contrasenia: usuario.contrasenia,
        telefono: usuario.telefono,
        direccion: usuario.direccion,
        fecha_registro: usuario.fecha_registro.map(|dt| dt.to_rfc3339()),
        rol: None,  // TODO: Agregar cuando se actualice el modelo
        id_refugio: None,  // TODO: Agregar cuando se actualice el modelo
    };

    Ok(Json(response))
}

#[utoipa::path(
    delete,
    path = "/usuarios/{id}",
    params(
        ("id" = Uuid, Path, description = "Usuario ID")
    ),
    responses(
        (status = 204, description = "Usuario deleted successfully"),
        (status = 404, description = "Usuario not found")
    ),
    tag = "usuarios"
)]
pub async fn delete_usuario(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.usuario_service.delete(id).await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}