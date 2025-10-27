use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::sync::Arc;

use super::{claims::AuthUser, JwtError};
use crate::state::AppState;

/// Extensión de request para agregar el usuario autenticado
pub struct AuthExtension(pub AuthUser);

/// Middleware de autenticación JWT
/// 
/// Valida el token JWT en el header Authorization y agrega
/// la información del usuario autenticado al request
pub async fn auth_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    // Extraer header Authorization
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(AuthError::MissingToken)?;
    
    // Extraer token del header (eliminar "Bearer ")
    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        return Err(AuthError::InvalidFormat);
    };
    
    // Validar token
    let claims = state.jwt_validator
        .validate_token(token)
        .map_err(AuthError::from)?;
    
    // Verificar que no esté expirado
    if claims.is_expired() {
        return Err(AuthError::Expired);
    }
    
    // Convertir claims a AuthUser
    let auth_user: AuthUser = claims.into();
    
    // Agregar usuario autenticado al request
    request.extensions_mut().insert(auth_user);
    
    // Continuar con la siguiente capa
    Ok(next.run(request).await)
}

/// Middleware opcional de autenticación
/// 
/// Similar al auth_middleware, pero no falla si no hay token.
/// Útil para rutas que pueden ser públicas o autenticadas.
pub async fn optional_auth_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Response {
    // Intentar extraer y validar token
    if let Some(auth_header) = request.headers().get("Authorization").and_then(|h| h.to_str().ok()) {
        if auth_header.starts_with("Bearer ") {
            let token = &auth_header[7..];
            if let Ok(claims) = state.jwt_validator.validate_token(token) {
                if !claims.is_expired() {
                    let auth_user: AuthUser = claims.into();
                    request.extensions_mut().insert(auth_user);
                }
            }
        }
    }
    
    // Continuar siempre, con o sin autenticación
    next.run(request).await
}

/// Errores de autenticación
#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    InvalidFormat,
    InvalidToken(String),
    Expired,
}

impl From<JwtError> for AuthError {
    fn from(err: JwtError) -> Self {
        match err {
            JwtError::MissingToken => AuthError::MissingToken,
            JwtError::InvalidFormat => AuthError::InvalidFormat,
            JwtError::Expired => AuthError::Expired,
            JwtError::InvalidToken(msg) => AuthError::InvalidToken(msg),
        }
    }
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AuthError::MissingToken => (
                StatusCode::UNAUTHORIZED,
                "Missing authorization token",
            ),
            AuthError::InvalidFormat => (
                StatusCode::UNAUTHORIZED,
                "Invalid authorization header format. Use: Authorization: Bearer <token>",
            ),
            AuthError::InvalidToken(_) => (
                StatusCode::UNAUTHORIZED,
                "Invalid or malformed token",
            ),
            AuthError::Expired => (
                StatusCode::UNAUTHORIZED,
                "Token has expired",
            ),
        };

        let body = Json(json!({
            "error": message,
            "status": status.as_u16(),
        }));

        (status, body).into_response()
    }
}

/// Extractor para obtener el usuario autenticado
/// 
/// Uso en handlers:
/// ```rust
/// use axum::extract::Extension;
/// use crate::auth::AuthUser;
/// 
/// async fn my_handler(Extension(user): Extension<AuthUser>) -> String {
///     format!("Hello, user {}!", user.id)
/// }
/// ```
pub type AuthenticatedUser = axum::extract::Extension<AuthUser>;
