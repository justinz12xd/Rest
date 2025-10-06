use std::sync::Arc;
use application::services::animal_service::AnimalService;

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
}
