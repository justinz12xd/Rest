use std::sync::Arc;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
use application::services::supervisor_service::SupervisorService;
use application::services::campania_service::CampaniaService;
use application::services::usuario_service::UsuarioService;
use application::services::causa_urgente_service::CausaUrgenteService;
use application::services::tipo_campania_service::TipoCampaniaService;
use application::services::voluntario_service::VoluntarioService;
use application::services::publicacion_service::PublicacionService;
use application::services::adopcion_service::AdopcionService;
use application::services::refugio_service::RefugioService;
use application::services::seguimiento_service::SeguimientoService;
use application::services::donacion_service::DonacionService;
use application::services::pago_service::PagoService;
use crate::infrastructure::storage::SupabaseStorageService;
use crate::infrastructure::webhook::WebhookClient;
use crate::infrastructure::stripe_client::StripeClient;
use crate::auth::JwtValidator;
use crate::notifications::WebSocketNotifier;
use sea_orm::DatabaseConnection;

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
    pub especie_service: Arc<EspecieService>,
    pub supervisor_service: Arc<SupervisorService>,
    pub campania_service: Arc<CampaniaService>,
    pub causa_urgente_service: Arc<CausaUrgenteService>,
    pub usuario_service: Arc<UsuarioService>,
    pub tipo_campania_service: Arc<TipoCampaniaService>,
    pub voluntario_service: Arc<VoluntarioService>,
    pub publicacion_service: Arc<PublicacionService>,
    pub adopcion_service: Arc<AdopcionService>,
    pub refugio_service: Arc<RefugioService>,
    pub seguimiento_service: Arc<SeguimientoService>,
    pub donacion_service: Arc<DonacionService>,
    pub pago_service: Arc<PagoService>,
    pub storage_service: Arc<SupabaseStorageService>,
    pub stripe_client: Arc<StripeClient>,
    pub webhook_client: Arc<WebhookClient>,
    pub websocket_notifier: Arc<WebSocketNotifier>,
    pub jwt_validator: Arc<JwtValidator>,
    pub db: DatabaseConnection,
}
