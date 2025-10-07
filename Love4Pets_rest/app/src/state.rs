use std::sync::Arc;
use application::services::animal_service::AnimalService;
use application::services::campania_service::CampaniaService;

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
    pub campania_service: Arc<CampaniaService>,
}
