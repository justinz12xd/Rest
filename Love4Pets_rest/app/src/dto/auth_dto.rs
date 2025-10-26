use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

/// Roles de usuario en el sistema
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "refugio")]
    Refugio,
    #[serde(rename = "admin")]
    Admin,
}

impl From<String> for UserRole {
    fn from(s: String) -> Self {
        match s.to_lowercase().as_str() {
            "refugio" => UserRole::Refugio,
            "admin" => UserRole::Admin,
            _ => UserRole::Normal,
        }
    }
}

impl ToString for UserRole {
    fn to_string(&self) -> String {
        match self {
            UserRole::Normal => "normal".to_string(),
            UserRole::Refugio => "refugio".to_string(),
            UserRole::Admin => "admin".to_string(),
        }
    }
}

/// Request para login
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Request para registro (solo usuarios normales)
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisterRequest {
    pub nombre: String,
    pub email: String,
    pub password: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
}

/// Response de autenticación
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AuthResponse {
    pub user: UserInfo,
    pub token: String,
}

/// Información del usuario autenticado
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserInfo {
    pub id_usuario: Uuid,
    pub nombre: String,
    pub email: String,
    pub rol: UserRole,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<String>,
    pub id_refugio: Option<Uuid>,
}

/// Datos para crear usuario refugio (solo admin)
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRefugioUserRequest {
    pub nombre: String,
    pub email: String,
    pub password: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub id_refugio: Uuid,
}
