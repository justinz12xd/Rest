use std::sync::Arc;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
<<<<<<< HEAD
use application::services::supervisor_service::SupervisorService;
=======
use application::services::campania_service::CampaniaService;
>>>>>>> dc33b7a29f324225aa4ce566ae3ff1fcf282278c

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
    pub especie_service: Arc<EspecieService>,
<<<<<<< HEAD
    pub supervisor_service: Arc<SupervisorService>,
=======
    pub campania_service: Arc<CampaniaService>,
>>>>>>> dc33b7a29f324225aa4ce566ae3ff1fcf282278c
}
