use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Claims del JWT de Supabase
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    /// Subject (user ID)
    pub sub: String,
    /// Email del usuario
    pub email: Option<String>,
    /// Rol del usuario
    pub role: Option<String>,
    /// Issued at (timestamp)
    pub iat: i64,
    /// Expiration time (timestamp)
    pub exp: i64,
    /// Issuer
    pub iss: Option<String>,
    /// Audience
    pub aud: Option<String>,
}

impl Claims {
    /// Obtiene el ID del usuario como UUID
    pub fn user_id(&self) -> Result<Uuid, uuid::Error> {
        Uuid::parse_str(&self.sub)
    }
    
    /// Verifica si el token ha expirado
    pub fn is_expired(&self) -> bool {
        let now = chrono::Utc::now().timestamp();
        self.exp < now
    }
    
    /// Verifica si el usuario tiene un rol específico
    pub fn has_role(&self, required_role: &str) -> bool {
        self.role.as_deref() == Some(required_role)
    }
}

/// Información del usuario autenticado extraída del token
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: Option<String>,
    pub role: Option<String>,
}

impl From<Claims> for AuthUser {
    fn from(claims: Claims) -> Self {
        Self {
            id: claims.user_id().unwrap_or_else(|_| Uuid::nil()),
            email: claims.email,
            role: claims.role,
        }
    }
}
