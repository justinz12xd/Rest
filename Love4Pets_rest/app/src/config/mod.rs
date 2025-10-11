use dotenvy::dotenv;
use anyhow::Result;

/// Configuración de la aplicación
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub host: String,
    pub port: u16,
}

impl AppConfig {
    /// Carga la configuración desde variables de entorno
    pub fn from_env() -> Result<Self> {
        dotenv().ok();
        
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set in .env file");
        
        let host = std::env::var("HOST")
            .unwrap_or_else(|_| "localhost".to_string());
        
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .expect("PORT must be a valid number");
        
        Ok(Self {
            database_url,
            host,
            port,
        })
    }
    
    /// Obtiene la dirección completa del servidor
    pub fn server_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
