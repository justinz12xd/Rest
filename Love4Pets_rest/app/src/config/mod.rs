use dotenvy::dotenv;
use anyhow::Result;

/// Configuración de la aplicación
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub supabase: SupabaseConfig,
    pub webhook_url: Option<String>,
    pub websocket_url: Option<String>,
    pub n8n_adoption_pending_url: Option<String>,
    pub n8n_adoption_accepted_url: Option<String>,
    pub n8n_adoption_rejected_url: Option<String>,
    /// URL del servicio de pagos para webhooks B2B (ej: http://localhost:8001)
    pub payments_service_url: Option<String>,
}

/// Configuración específica para Supabase
#[derive(Debug, Clone)]
pub struct SupabaseConfig {
    pub url: String,
    pub key: String,
    pub storage_url: String,
    pub jwt_secret: String,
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
        
        let supabase_url = std::env::var("SUPABASE_URL")
            .expect("SUPABASE_URL must be set in .env file");
        
        let supabase_key = std::env::var("SUPABASE_KEY")
            .expect("SUPABASE_KEY must be set in .env file");
        
        let supabase_jwt_secret = std::env::var("SUPABASE_JWT_SECRET")
            .expect("SUPABASE_JWT_SECRET must be set in .env file");
        
        let supabase_config = SupabaseConfig {
            url: supabase_url.clone(),
            key: supabase_key,
            storage_url: format!("{}/storage/v1", supabase_url),
            jwt_secret: supabase_jwt_secret,
        };
        
        // URL del webhook para notificaciones (opcional)
        let webhook_url = std::env::var("WEBHOOK_URL").ok();
        
        // URL del servidor WebSocket para notificaciones en tiempo real (opcional)
        let websocket_url = std::env::var("WEBSOCKET_URL").ok();
        
        // URLs de webhooks de n8n para automatización de emails (opcional)
        let n8n_adoption_pending_url = std::env::var("N8N_ADOPTION_PENDING_URL").ok();
        let n8n_adoption_accepted_url = std::env::var("N8N_ADOPTION_ACCEPTED_URL").ok();
        let n8n_adoption_rejected_url = std::env::var("N8N_ADOPTION_REJECTED_URL").ok();
        
        // URL del servicio de pagos para webhooks B2B (opcional)
        let payments_service_url = std::env::var("PAYMENTS_SERVICE_URL").ok();
        
        Ok(Self {
            database_url,
            host,
            port,
            supabase: supabase_config,
            webhook_url,
            websocket_url,
            n8n_adoption_pending_url,
            n8n_adoption_accepted_url,
            n8n_adoption_rejected_url,
            payments_service_url,
        })
    }
    
    /// Obtiene la dirección completa del servidor
    pub fn server_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
