use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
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
    validation: Validation,
}

impl JwtValidator {
    /// Crea un nuevo validador JWT con el secret de Supabase
    pub fn new(jwt_secret: &str) -> Result<Self, JwtError> {
        // Decodificar el secret en base64 (Supabase usa base64)
        let secret_bytes = general_purpose::STANDARD.decode(jwt_secret)
            .map_err(|e| JwtError::InvalidToken(format!("Invalid base64 secret: {}", e)))?;
        
        let decoding_key = DecodingKey::from_secret(&secret_bytes);
        
        // Configurar validación
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_audience(&["authenticated"]);
        validation.validate_exp = true;
        
        Ok(Self {
            decoding_key,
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
