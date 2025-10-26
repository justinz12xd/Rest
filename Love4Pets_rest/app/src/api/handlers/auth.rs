// NOTA: Este handler está temporalmente deshabilitado hasta que se agregue DatabaseConnection a AppState
// o se cree un AuthService que use los repositorios existentes

/*
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;
use std::sync::Arc;
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait, Set, ActiveModelTrait};
use chrono::Utc;

use crate::{
    dto::auth_dto::{
        LoginRequest, RegisterRequest, AuthResponse, UserInfo, UserRole,
    },
    state::AppState,
};
use entity::entities::{usuario, prelude::Usuario};

/// POST /api/auth/login - Login con email/password
#[utoipa::path(
    post,
    path = "/api/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login exitoso", body = AuthResponse),
        (status = 401, description = "Credenciales inválidas"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Autenticación"
)]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    // Buscar usuario por email
    let usuario = Usuario::find()
        .filter(usuario::Column::Email.eq(&payload.email))
        .one(&state.db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error buscando usuario: {}", e),
            )
        })?;

    let usuario = match usuario {
        Some(u) => u,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Credenciales inválidas".to_string(),
            ))
        }
    };

    // Verificar contraseña (por ahora comparación simple, luego usar bcrypt)
    if usuario.contrasenia != payload.password {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Credenciales inválidas".to_string(),
        ));
    }

    // Obtener rol del usuario (default: normal)
    let rol_str = usuario.rol.clone().unwrap_or_else(|| "normal".to_string());
    let rol = UserRole::from(rol_str);

    // Generar token (por ahora simple, luego usar JWT)
    let token = format!("token_{}", Uuid::new_v4());

    // Crear respuesta
    let user_info = UserInfo {
        id_usuario: usuario.id_usuario,
        nombre: usuario.nombre.clone(),
        email: usuario.email.clone(),
        rol,
        telefono: usuario.telefono.clone(),
        direccion: usuario.direccion.clone(),
        fecha_registro: usuario.fecha_registro.map(|d| d.to_string()),
        id_refugio: usuario.id_refugio,
    };

    Ok(Json(AuthResponse {
        user: user_info,
        token,
    }))
}

/// POST /api/auth/register - Registro de usuarios normales
#[utoipa::path(
    post,
    path = "/api/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Usuario registrado exitosamente", body = AuthResponse),
        (status = 400, description = "Datos inválidos o email ya existe"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Autenticación"
)]
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, String)> {
    // Verificar que el email no exista
    let existing = Usuario::find()
        .filter(usuario::Column::Email.eq(&payload.email))
        .one(&state.db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error verificando email: {}", e),
            )
        })?;

    if existing.is_some() {
        return Err((
            StatusCode::BAD_REQUEST,
            "El email ya está registrado".to_string(),
        ));
    }

    // Crear nuevo usuario
    let nuevo_usuario = usuario::ActiveModel {
        id_usuario: Set(Uuid::new_v4()),
        nombre: Set(payload.nombre.clone()),
        email: Set(payload.email.clone()),
        contrasenia: Set(payload.password.clone()), // TODO: Hashear con bcrypt
        telefono: Set(payload.telefono.clone()),
        direccion: Set(payload.direccion.clone()),
        fecha_registro: Set(Some(Utc::now().date_naive())),
        rol: Set(Some("normal".to_string())),
        id_refugio: Set(None),
    };

    let usuario_creado = nuevo_usuario.insert(&state.db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error creando usuario: {}", e),
        )
    })?;

    // Generar token
    let token = format!("token_{}", Uuid::new_v4());

    // Crear respuesta
    let user_info = UserInfo {
        id_usuario: usuario_creado.id_usuario,
        nombre: usuario_creado.nombre,
        email: usuario_creado.email,
        rol: UserRole::Normal,
        telefono: usuario_creado.telefono,
        direccion: usuario_creado.direccion,
        fecha_registro: usuario_creado.fecha_registro.map(|d| d.to_string()),
        id_refugio: None,
    };

    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            user: user_info,
            token,
        }),
    ))
}

/// GET /api/auth/me - Obtener usuario actual (requiere token)
#[utoipa::path(
    get,
    path = "/api/auth/me",
    responses(
        (status = 200, description = "Usuario actual", body = UserInfo),
        (status = 401, description = "No autenticado"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Autenticación",
    security(
        ("bearer_token" = [])
    )
)]
pub async fn me(
    State(_state): State<Arc<AppState>>,
    // TODO: Extraer usuario del token JWT
) -> Result<Json<UserInfo>, (StatusCode, String)> {
    // Por ahora devolver error, implementar cuando se agregue JWT
    Err((
        StatusCode::NOT_IMPLEMENTED,
        "Endpoint no implementado aún. Requiere JWT middleware".to_string(),
    ))
}
*/

// ==================== IMPLEMENTACIÓN FUNCIONAL ====================
// Login básico funcional para continuar con el proyecto

use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait};
use crate::state::AppState;
use entity::entities::{usuario, prelude::Usuario};

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub nombre: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserInfo>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserInfo {
    pub id_usuario: String,
    pub nombre: String,
    pub email: String,
    pub rol: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_refugio: Option<String>,
}

fn json_error(status: StatusCode, message: String) -> (StatusCode, Json<ErrorResponse>) {
    (
        status,
        Json(ErrorResponse {
            error: status.to_string(),
            message,
        }),
    )
}

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login exitoso", body = AuthResponse),
        (status = 401, description = "Credenciales inválidas"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Autenticación"
)]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Buscar usuario por email
    let usuario_result = Usuario::find()
        .filter(usuario::Column::Email.eq(&payload.email))
        .one(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando usuario: {}", e),
        ))?;

    let usuario = match usuario_result {
        Some(u) => u,
        None => {
            return Ok(Json(AuthResponse {
                success: false,
                message: "Credenciales inválidas".to_string(),
                user: None,
            }));
        }
    };

    // Verificar contraseña (por ahora comparación directa, en producción usar bcrypt)
    if usuario.contrasenia != payload.password {
        return Ok(Json(AuthResponse {
            success: false,
            message: "Credenciales inválidas".to_string(),
            user: None,
        }));
    }

    // Login exitoso - retornar datos del usuario
    Ok(Json(AuthResponse {
        success: true,
        message: "Login exitoso".to_string(),
        user: Some(UserInfo {
            id_usuario: usuario.id_usuario.to_string(),
            nombre: usuario.nombre,
            email: usuario.email,
            rol: usuario.rol.unwrap_or("normal".to_string()),
            id_refugio: usuario.id_refugio.map(|id| id.to_string()),
        }),
    }))
}

#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 501, description = "No implementado todavía")
    ),
    tag = "Autenticación"
)]
pub async fn register(
    State(_state): State<Arc<AppState>>,
    Json(_payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    Err(json_error(
        StatusCode::NOT_IMPLEMENTED,
        "Endpoint de registro no implementado todavía".to_string(),
    ))
}

#[utoipa::path(
    get,
    path = "/auth/me",
    responses(
        (status = 501, description = "No implementado - Requiere JWT middleware")
    ),
    tag = "Autenticación"
)]
pub async fn me(
    State(_state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    Err(json_error(
        StatusCode::NOT_IMPLEMENTED,
        "Endpoint no implementado. Requiere JWT middleware para extraer usuario del token".to_string(),
    ))
}
