use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use domain::models::{NewUsuario, UpdateUsuario};
use crate::state::AppState;
use crate::dto::UsuarioDto::{CreateUsuarioDto, UpdateUsuarioDto, UsuarioResponse};
use uuid::Uuid;

pub async fn list(State(state): State<Arc<AppState>>) -> Result<Json<Vec<UsuarioResponse>>, (StatusCode, String)> {
    let usuarios = state.usuario_service.list().await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let res = usuarios.into_iter().map(|u| UsuarioResponse {
        id_usuario: u.id_usuario,
        nombre: u.nombre,
        email: u.email,
        contrasenia: u.contrasenia,
        telefono: u.telefono,
        direccion: u.direccion,
        fecha_registro: u.fecha_registro,
    }).collect();
    Ok(Json(res))
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<Json<UsuarioResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let opt = state.usuario_service.get(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    match opt {
        Some(u) => Ok(Json(UsuarioResponse {
            id_usuario: u.id_usuario,
            nombre: u.nombre,
            email: u.email,
            contrasenia: u.contrasenia,
            telefono: u.telefono,
            direccion: u.direccion,
            fecha_registro: u.fecha_registro,
        })),
        None => Err((StatusCode::NOT_FOUND, "not found".into()))
    }
}

pub async fn create(State(state): State<Arc<AppState>>, Json(payload): Json<CreateUsuarioDto>) -> Result<(StatusCode, Json<UsuarioResponse>), (StatusCode, String)> {
    let new = NewUsuario {
        nombre: payload.nombre,
        email: payload.email,
        contrasenia: payload.contrasenia,
        telefono: payload.telefono,
        direccion: payload.direccion,
        fecha_registro: payload.fecha_registro,
    };
    let created = state.usuario_service.create(new).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok((StatusCode::CREATED, Json(UsuarioResponse {
        id_usuario: created.id_usuario,
        nombre: created.nombre,
        email: created.email,
        contrasenia: created.contrasenia,
        telefono: created.telefono,
        direccion: created.direccion,
        fecha_registro: created.fecha_registro,
    })))
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(payload): Json<UpdateUsuarioDto>) -> Result<Json<UsuarioResponse>, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    let update = UpdateUsuario {
        nombre: payload.nombre,
        email: payload.email,
        contrasenia: payload.contrasenia,
        telefono: payload.telefono,
        direccion: payload.direccion,
        fecha_registro: payload.fecha_registro,
    };
    let updated = state.usuario_service.update(id, update).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(UsuarioResponse {
        id_usuario: updated.id_usuario,
        nombre: updated.nombre,
        email: updated.email,
        contrasenia: updated.contrasenia,
        telefono: updated.telefono,
        direccion: updated.direccion,
        fecha_registro: updated.fecha_registro,
    }))
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::parse_str(&id).map_err(|_| (StatusCode::BAD_REQUEST, "invalid uuid".into()))?;
    state.usuario_service.delete(id).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}