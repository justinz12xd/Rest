use std::sync::Arc;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
    pub especie_service: Arc<EspecieService>,
}
