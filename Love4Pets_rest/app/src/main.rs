mod state;
mod config;
mod infrastructure;
mod api;
mod auth;
mod notifications;
mod dto {
    pub mod animal_dto;
    pub mod especie_dto;
    pub mod supervisor_dto;
    pub mod campania_dto;
    pub mod causa_urgente_dto;
    pub mod usuario_dto;
    pub mod tipo_campania_dto;
    pub mod voluntario_dto;
    pub mod publicacion_dto;
    pub mod adopcion_dto;
    pub mod refugio_dto;
    pub mod seguimiento_dto;
    pub mod donacion_dto;
    pub mod pago_dto;
    pub mod storage_dto;
    pub mod auth_dto;
    
    // Re-export auth_dto types for convenience
    
}

use anyhow::Result;
use config::AppConfig;
use infrastructure::{database, server};

#[tokio::main]
async fn main() -> Result<()> {
    // Inicializar logger
    tracing_subscriber::fmt::init();
    
    // Cargar configuración
    let config = AppConfig::from_env()?;
    
    // Conectar a base de datos
    let db = database::connect_database(&config.database_url).await?;
    
    // Crear repositorios y servicios
    let repositories = database::create_repositories(db.clone());
    let app_state = database::create_services(
        repositories,
        config.supabase.clone(),
        config.webhook_url.clone(),
        config.websocket_url.clone(),
        config.n8n_adoption_pending_url.clone(),
        config.n8n_adoption_accepted_url.clone(),
        config.n8n_adoption_rejected_url.clone(),
        config.payments_service_url.clone(),
        db
    );
    
    // Crear aplicación con rutas y middleware
    let app = server::create_app(app_state);
    
    // Iniciar servidor
    let address = config.server_address();
    println!("Server running at http://{}", address);
    
    let listener = tokio::net::TcpListener::bind(&address).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
