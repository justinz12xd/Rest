use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Validation, Algorithm, Header};
use base64::{Engine as _, engine::general_purpose};
use super::claims::Claims;

/// Errores de validación JWT
#[derive(Debug, thiserror::Error)]
pub enum JwtError {
    #[error("Invalid token: {0}")]
    InvalidToken(String),
    
    #[error("Token expired")]
    Expired,
    
    #[error("Missing authorization header")]
    MissingToken,
    
    #[error("Invalid authorization header format")]
    InvalidFormat,
}

/// Servicio de validación de JWT
#[derive(Clone)]
pub struct JwtValidator {
    decoding_key: DecodingKey,
    encoding_key: EncodingKey,
    validation: Validation,
}

impl JwtValidator {
    /// Crea un nuevo validador JWT con el secret de Supabase
    /// Soporta ambos formatos: base64 (Supabase) y texto plano (JWT-AUTH)
    pub fn new(jwt_secret: &str) -> Result<Self, JwtError> {
        // Intentar decodificar como base64 primero (formato Supabase)
        // Si falla, usar el secret directamente como texto plano (formato JWT-AUTH)
        let secret_bytes = match general_purpose::STANDARD.decode(jwt_secret) {
            Ok(decoded) => decoded,
            Err(_) => {
                // Si no es base64 válido, usar el secret directamente como bytes
                jwt_secret.as_bytes().to_vec()
            }
        };
        
        let decoding_key = DecodingKey::from_secret(&secret_bytes);
        let encoding_key = EncodingKey::from_secret(&secret_bytes);
        
        // Configurar validación
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_audience(&["authenticated"]);
        validation.validate_exp = true;
        
        Ok(Self {
            decoding_key,
            encoding_key,
            validation,
        })
    }
    
    /// Valida un token JWT y retorna los claims
    pub fn validate_token(&self, token: &str) -> Result<Claims, JwtError> {
        let token_data = decode::<Claims>(
            token,
            &self.decoding_key,
            &self.validation,
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => JwtError::Expired,
            _ => JwtError::InvalidToken(e.to_string()),
        })?;
        
        Ok(token_data.claims)
    }
    
    /// Crea un nuevo token JWT
    pub fn create_token(&self, user_id: &str, email: Option<&str>, role: Option<&str>) -> Result<String, JwtError> {
        let now = chrono::Utc::now().timestamp();
        let expiration = now + 86400; // 24 horas
        
        let claims = Claims {
            sub: user_id.to_string(),
            email: email.map(|e| e.to_string()),
            role: role.map(|r| r.to_string()),
            exp: expiration,
            iat: now,
            iss: Some("love4pets-api".to_string()),
            aud: Some("authenticated".to_string()),
        };
        
        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| JwtError::InvalidToken(format!("Token creation failed: {}", e)))
    }
    
    /// Extrae el token del header Authorization
    pub fn extract_token(auth_header: &str) -> Result<&str, JwtError> {
        auth_header
            .strip_prefix("Bearer ")
            .ok_or(JwtError::InvalidFormat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_token() {
        let header = "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...";
        let token = JwtValidator::extract_token(header).unwrap();
        assert_eq!(token, "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...");
    }

    #[test]
    fn test_invalid_format() {
        let header = "InvalidFormat token";
        let result = JwtValidator::extract_token(header);
        assert!(result.is_err());
    }
}
