use std::sync::Arc;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
use application::services::supervisor_service::SupervisorService;
use application::services::campania_service::CampaniaService;
use application::services::usuario_service::UsuarioService;
use application::services::causa_urgente_service::CausaUrgenteService;
use application::services::tipo_campania_service::TipoCampaniaService;

#[derive(Clone)]
pub struct AppState {
    pub animal_service: Arc<AnimalService>,
    pub especie_service: Arc<EspecieService>,
    pub supervisor_service: Arc<SupervisorService>,
    pub campania_service: Arc<CampaniaService>,
    pub causa_urgente_service: Arc<CausaUrgenteService>,
    pub usuario_service: Arc<UsuarioService>,
<<<<<<< HEAD
    pub tipo_campania_service: Arc<TipoCampaniaService>,
=======
    pub voluntario_service: Arc<application::services::voluntario_service::VoluntarioService>,
>>>>>>> 1b584ba53f53b6a186c9b8b211ca5774ffa8267b
}
