use axum::{
    extract::{Extension, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use crate::state::AppState;
use crate::auth::AuthUser;

/// Request para validar token JWT de Supabase
#[derive(Debug, Deserialize, ToSchema)]
pub struct ValidateTokenRequest {
    /// Token JWT obtenido de Supabase en el frontend
    pub token: String,
}

/// Respuesta de autenticación
#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub message: String,
    pub user_id: String,
    pub email: Option<String>,
    pub role: Option<String>,
}

/// POST /auth/login - Valida el token de Supabase (el frontend ya hizo login)
#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = ValidateTokenRequest,
    responses(
        (status = 200, description = "Token validated successfully", body = AuthResponse),
        (status = 401, description = "Invalid or expired token")
    ),
    tag = "auth"
)]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ValidateTokenRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    // Validar el token JWT de Supabase
    let claims = state
        .jwt_validator
        .validate_token(&payload.token)
        .map_err(|e| (StatusCode::UNAUTHORIZED, format!("Invalid token: {}", e)))?;
    
    // Verificar expiración
    if claims.is_expired() {
        return Err((StatusCode::UNAUTHORIZED, "Token expired".to_string()));
    }
    
    let auth_user: AuthUser = claims.into();
    
    Ok(Json(AuthResponse {
        message: "Token validated successfully".to_string(),
        user_id: auth_user.id.to_string(),
        email: auth_user.email,
        role: auth_user.role,
    }))
}

/// POST /auth/register - Valida el token del nuevo usuario (el frontend ya hizo registro en Supabase)
#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = ValidateTokenRequest,
    responses(
        (status = 201, description = "User registered and token validated", body = AuthResponse),
        (status = 401, description = "Invalid or expired token")
    ),
    tag = "auth"
)]
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ValidateTokenRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, String)> {
    // Validar el token JWT de Supabase
    let claims = state
        .jwt_validator
        .validate_token(&payload.token)
        .map_err(|e| (StatusCode::UNAUTHORIZED, format!("Invalid token: {}", e)))?;
    
    let auth_user: AuthUser = claims.into();
    
    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            message: "User registered successfully".to_string(),
            user_id: auth_user.id.to_string(),
            email: auth_user.email,
            role: auth_user.role,
        }),
    ))
}

/// GET /auth/me - Obtiene información del usuario autenticado
/// 
/// Requiere header: Authorization: Bearer <token>
#[utoipa::path(
    get,
    path = "/auth/me",
    responses(
        (status = 200, description = "User information", body = AuthResponse),
        (status = 401, description = "Not authenticated - missing or invalid token")
    ),
    tag = "auth",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn me(
    Extension(user): Extension<AuthUser>,
) -> Json<AuthResponse> {
    Json(AuthResponse {
        message: "Authenticated user information".to_string(),
        user_id: user.id.to_string(),
        email: user.email,
        role: user.role,
    })
}


