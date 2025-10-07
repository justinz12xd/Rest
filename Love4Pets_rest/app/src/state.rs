use std::sync::Arc;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
use application::services::supervisor_service::SupervisorService;
use application::services::campania_service::CampaniaService;

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
    pub especie_service: Arc<EspecieService>,
    pub supervisor_service: Arc<SupervisorService>,
    pub campania_service: Arc<CampaniaService>,
}
