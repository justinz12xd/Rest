use std::sync::Arc;
use sea_orm::{Database, DatabaseConnection, ConnectOptions};
use anyhow::Result;
use std::time::Duration;

use adapter::repositories::{
    animal_repo_seaorm::SeaOrmAnimalRepository,
    especie_repo_seaorm::SeaOrmEspecieRepository,
    supervisor_repo_seaorm::SeaOrmSupervisorRepository,
    compania_repo_seaorm::SeaOrmCampaniaRepository,
    causa_urgente_repo_seaorm::SeaOrmCausaUrgenteRepository,
    usuario_repo_seaorm::SeaOrmUsuarioRepository,
    tipo_campania_seaorm::SeaOrmTipoCampaniaRepository,
    voluntario_repo_seaorm::SeaOrmVoluntarioRepository,
    publicacion_repo_seaorm::SeaOrmPublicacionRepository,
    adopcion_repo_seaorm::SeaOrmAdopcionRepository,
    refugio_repo_seaorm::SeaOrmRefugioRepository,
    seguimiento_repo_seaorm::SeaOrmSeguimientoRepository,
    donacion_repo_seaorm::SeaOrmDonacionRepository,
    pago_repo_seaorm::SeaOrmPagoRepository,
};

use application::services::{
    animal_service::AnimalService,
    especie_service::EspecieService,
    supervisor_service::SupervisorService,
    campania_service::CampaniaService,
    causa_urgente_service::CausaUrgenteService,
    usuario_service::UsuarioService,
    tipo_campania_service::TipoCampaniaService,
    voluntario_service::VoluntarioService,
    publicacion_service::PublicacionService,
    adopcion_service::AdopcionService,
    refugio_service::RefugioService,
    seguimiento_service::SeguimientoService,
    donacion_service::DonacionService,
    pago_service::PagoService,
};

use crate::config::SupabaseConfig;
use crate::infrastructure::storage::SupabaseStorageService;
use crate::auth::JwtValidator;
use crate::notifications::WebSocketNotifier;

use application::ports::{
    animal_repository::AnimalRepository,
    especie_repository::EspecieRepository,
    supervisor_repository::SupervisorRepository,
    campania_repository::CampaniaRepository,
    causa_urgente_repository::CausaUrgenteRepository,
    usuario_repository::UsuarioRepository,
    tipo_campania_repository::TipoCampaniaRepository,
    voluntario_repository::VoluntarioRepository,
    publicacion_repository::PublicacionRepository,
    adopcion_repository::AdopcionRepository,
    refugio_repository::RefugioRepository,
    seguimiento_repository::SeguimientoRepository,
    donacion_repository::DonacionRepository,
    pago_repository::PagoRepository,
};

use crate::state::AppState;

/// Conecta a la base de datos con configuración optimizada de pool
pub async fn connect_database(database_url: &str) -> Result<DatabaseConnection> {
    let mut opt = ConnectOptions::new(database_url.to_owned());
    
    // Configurar pool con UNA SOLA CONEXIÓN para evitar conflictos de prepared statements
    // El problema ocurre cuando múltiples conexiones intentan usar el mismo prepared statement
    opt.max_connections(1)          // CRÍTICO: Solo 1 conexión
        .min_connections(1)          
        .connect_timeout(Duration::from_secs(10))
        .acquire_timeout(Duration::from_secs(30))  // Aumentado para esperar la conexión
        .idle_timeout(Duration::from_secs(600))    // Mantener conexión viva más tiempo
        .max_lifetime(Duration::from_secs(7200))   // Lifetime más largo
        .sqlx_logging(false);  // Desactivar logging para mejorar performance
    
    let db = Database::connect(opt).await?;
    println!("✅ Database connected with single connection pool");
    Ok(db)
}

/// Crea todos los repositorios a partir de una conexión de base de datos
pub fn create_repositories(db: DatabaseConnection) -> RepositoryContainer {
    RepositoryContainer {
        animal: Arc::new(SeaOrmAnimalRepository::new(db.clone())),
        especie: Arc::new(SeaOrmEspecieRepository::new(db.clone())),
        supervisor: Arc::new(SeaOrmSupervisorRepository::new(db.clone())),
        campania: Arc::new(SeaOrmCampaniaRepository::new(db.clone())),
        causa_urgente: Arc::new(SeaOrmCausaUrgenteRepository::new(db.clone())),
        usuario: Arc::new(SeaOrmUsuarioRepository::new(db.clone())),
        tipo_campania: Arc::new(SeaOrmTipoCampaniaRepository::new(db.clone())),
        voluntario: Arc::new(SeaOrmVoluntarioRepository::new(db.clone())),
        publicacion: Arc::new(SeaOrmPublicacionRepository::new(db.clone())),
        adopcion: Arc::new(SeaOrmAdopcionRepository::new(db.clone())),
        refugio: Arc::new(SeaOrmRefugioRepository::new(db.clone())),
        seguimiento: Arc::new(SeaOrmSeguimientoRepository::new(db.clone())),
        donacion: Arc::new(SeaOrmDonacionRepository::new(db.clone())),
        pago: Arc::new(SeaOrmPagoRepository::new(db.clone())),
    }
}

/// Contenedor de repositorios
pub struct RepositoryContainer {
    pub animal: Arc<dyn AnimalRepository>,
    pub especie: Arc<dyn EspecieRepository>,
    pub supervisor: Arc<dyn SupervisorRepository>,
    pub campania: Arc<dyn CampaniaRepository>,
    pub causa_urgente: Arc<dyn CausaUrgenteRepository>,
    pub usuario: Arc<dyn UsuarioRepository>,
    pub tipo_campania: Arc<dyn TipoCampaniaRepository>,
    pub voluntario: Arc<dyn VoluntarioRepository>,
    pub publicacion: Arc<dyn PublicacionRepository>,
    pub adopcion: Arc<dyn AdopcionRepository>,
    pub refugio: Arc<dyn RefugioRepository>,
    pub seguimiento: Arc<dyn SeguimientoRepository>,
    pub donacion: Arc<dyn DonacionRepository>,
    pub pago: Arc<dyn PagoRepository>,
}

/// Crea todos los servicios a partir de los repositorios
pub fn create_services(
    repos: RepositoryContainer,
    supabase_config: SupabaseConfig,
    webhook_url: Option<String>,
    websocket_url: Option<String>,
    n8n_adoption_pending_url: Option<String>,
    n8n_adoption_accepted_url: Option<String>,
    n8n_adoption_rejected_url: Option<String>,
    payments_service_url: Option<String>,
    db: DatabaseConnection
) -> Arc<AppState> {
    let storage_service = SupabaseStorageService::new(supabase_config.clone());
    let stripe_client = crate::infrastructure::stripe_client::StripeClient::new();
    let webhook_client = crate::infrastructure::webhook::WebhookClient::new(
        webhook_url,
        n8n_adoption_pending_url.clone(),
        n8n_adoption_accepted_url.clone(),
        n8n_adoption_rejected_url.clone(),
        payments_service_url.clone(),
    );
    let websocket_notifier = WebSocketNotifier::new(websocket_url);
    
    // Log WebSocket configuration status
    if websocket_notifier.is_enabled() {
        println!("🔌 WebSocket notifications enabled");
    } else {
        println!("⚠️  WebSocket notifications disabled (WEBSOCKET_URL not set)");
    }
    
    // Log n8n configuration status
    let n8n_enabled = n8n_adoption_pending_url.is_some() 
        || n8n_adoption_accepted_url.is_some() 
        || n8n_adoption_rejected_url.is_some();
        
    if n8n_enabled {
        println!("\n📧 n8n Email Automation Status:");
        if n8n_adoption_pending_url.is_some() {
            println!("  ✅ PENDING notifications enabled");
        } else {
            println!("  ❌ PENDING notifications disabled (N8N_ADOPTION_PENDING_URL not set)");
        }
        if n8n_adoption_accepted_url.is_some() {
            println!("  ✅ ACCEPTED notifications enabled");
        } else {
            println!("  ❌ ACCEPTED notifications disabled (N8N_ADOPTION_ACCEPTED_URL not set)");
        }
        if n8n_adoption_rejected_url.is_some() {
            println!("  ✅ REJECTED notifications enabled");
        } else {
            println!("  ❌ REJECTED notifications disabled (N8N_ADOPTION_REJECTED_URL not set)");
        }
    } else {
        println!("⚠️  n8n email automation completely disabled (no N8N URLs set)");
    }
    
    // Log B2B webhooks configuration status
    if payments_service_url.is_some() {
        println!("🤝 B2B Partner webhooks enabled (via Payments Service)");
    } else {
        println!("⚠️  B2B Partner webhooks disabled (PAYMENTS_SERVICE_URL not set)");
    }
    
    // Crear validador JWT
    let jwt_validator = JwtValidator::new(&supabase_config.jwt_secret)
        .expect("Failed to create JWT validator");
    
    let app_state = AppState {
        animal_service: Arc::new(AnimalService::new(repos.animal)),
        especie_service: Arc::new(EspecieService::new(repos.especie)),
        supervisor_service: Arc::new(SupervisorService::new(repos.supervisor)),
        campania_service: Arc::new(CampaniaService::new(repos.campania)),
        causa_urgente_service: Arc::new(CausaUrgenteService::new(repos.causa_urgente)),
        usuario_service: Arc::new(UsuarioService::new(repos.usuario)),
        tipo_campania_service: Arc::new(TipoCampaniaService::new(repos.tipo_campania)),
        voluntario_service: Arc::new(VoluntarioService::new(repos.voluntario)),
        publicacion_service: Arc::new(PublicacionService::new(repos.publicacion)),
        adopcion_service: Arc::new(AdopcionService::new(repos.adopcion)),
        refugio_service: Arc::new(RefugioService::new(repos.refugio)),
        seguimiento_service: Arc::new(SeguimientoService::new(repos.seguimiento)),
        donacion_service: Arc::new(DonacionService::new(repos.donacion)),
        pago_service: Arc::new(PagoService::new(repos.pago)),
        storage_service: Arc::new(storage_service),
        stripe_client: Arc::new(stripe_client),
        webhook_client: Arc::new(webhook_client),
        websocket_notifier: Arc::new(websocket_notifier),
        jwt_validator: Arc::new(jwt_validator),
        db,
    };
    
    Arc::new(app_state)
}
