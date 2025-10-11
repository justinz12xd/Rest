use axum::{Router, routing::get, http::Method};
use dotenvy::dotenv;
use sea_orm::Database;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use adapter::repositories::animal_repo_seaorm::SeaOrmAnimalRepository;
use adapter::repositories::especie_repo_seaorm::SeaOrmEspecieRepository;
use adapter::repositories::supervisor_repo_seaorm::SeaOrmSupervisorRepository;
use adapter::repositories::compania_repo_seaorm::SeaOrmCampaniaRepository;
use adapter::repositories::causa_urgente_repo_seaorm::SeaOrmCausaUrgenteRepository;
use adapter::repositories::usuario_repo_seaorm::SeaOrmUsuarioRepository;
use adapter::repositories::tipo_campania_seaorm::SeaOrmTipoCampaniaRepository;
use adapter::repositories::voluntario_repo_seaorm::SeaOrmVoluntarioRepository;
use adapter::repositories::publicacion_repo_seaorm::SeaOrmPublicacionRepository;
use adapter::repositories::adopcion_repo_seaorm::SeaOrmAdopcionRepository;
use adapter::repositories::refugio_repo_seaorm::SeaOrmRefugioRepository;
use adapter::repositories::seguimiento_repo_seaorm::SeaOrmSeguimientoRepository;
use adapter::repositories::donacion_repo_seaorm::SeaOrmDonacionRepository;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
use application::services::supervisor_service::SupervisorService;
use application::services::campania_service::CampaniaService;
use application::services::causa_urgente_service::CausaUrgenteService;
use application::services::usuario_service::UsuarioService;
use application::services::tipo_campania_service::TipoCampaniaService;
use application::services::voluntario_service::VoluntarioService;
use application::services::publicacion_service::PublicacionService;
use application::services::adopcion_service::AdopcionService;
use application::services::refugio_service::RefugioService;
use application::services::seguimiento_service::SeguimientoService;
use application::services::donacion_service::DonacionService;

use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod state;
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

}
mod routes {
    pub mod animal;
    pub mod especie;
    pub mod supervisor;
    pub mod campania;
    pub mod causa_urgente;
    pub mod usuario;
    pub mod tipo_campania;
    pub mod voluntario;
    pub mod publicacion;
    pub mod adopcion;
    pub mod refugio;
    pub mod seguimiento;
    pub mod donacion;
}

use crate::state::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::animal::get_animals,
        routes::animal::get_animal_by_id,
        routes::animal::create_animal,
        routes::animal::update_animal,
        routes::animal::delete_animal,
        routes::especie::get_especies,
        routes::especie::get_especie_by_id,
        routes::especie::create_especie,
        routes::especie::update_especie,
        routes::especie::delete_especie,
        routes::supervisor::get_supervisors,
        routes::supervisor::get_supervisor_by_id,
        routes::supervisor::create_supervisor,
        routes::supervisor::update_supervisor,
        routes::supervisor::delete_supervisor,
        routes::campania::get_campanias,
        routes::campania::get_campania_by_id,
        routes::campania::create_campania,
        routes::campania::update_campania,
        routes::campania::delete_campania,
        routes::causa_urgente::get_causas_urgentes,
        routes::causa_urgente::get_causa_urgente_by_id,
        routes::causa_urgente::create_causa_urgente,
        routes::causa_urgente::update_causa_urgente,
        routes::causa_urgente::delete_causa_urgente,
        routes::usuario::get_usuarios,
        routes::usuario::get_usuario_by_id,
        routes::usuario::create_usuario,
        routes::usuario::update_usuario,
        routes::usuario::delete_usuario,
        routes::tipo_campania::get_tipo_campanias,
        routes::tipo_campania::get_tipo_campania_by_id,
        routes::tipo_campania::create_tipo_campania,
        routes::tipo_campania::update_tipo_campania,
        routes::tipo_campania::delete_tipo_campania,
        routes::voluntario::list_voluntarios,
        routes::voluntario::find_by_id,
        routes::voluntario::create_voluntario,
        routes::voluntario::update_voluntario,
        routes::voluntario::delete_voluntario,
        routes::publicacion::get_publicaciones,
        routes::publicacion::get_publicacion_by_id,
        routes::publicacion::create_publicacion,
        routes::publicacion::update_publicacion,
        routes::publicacion::delete_publicacion,
        routes::adopcion::list_adopciones,
        routes::adopcion::get_adopcion_by_id,
        routes::adopcion::create_adopcion,
        routes::adopcion::update_adopcion,
        routes::adopcion::delete_adopcion,
        routes::refugio::get_refugios,
        routes::refugio::get_refugio_by_id,
        routes::refugio::create_refugio,
        routes::refugio::update_refugio,
        routes::refugio::delete_refugio,
        routes::seguimiento::get_seguimientos,
        routes::seguimiento::get_seguimiento_by_id,
        routes::seguimiento::create_seguimiento,
        routes::seguimiento::update_seguimiento,
        routes::seguimiento::delete_seguimiento,
        routes::donacion::get_donaciones,
        routes::donacion::get_donacion_by_id,
        routes::donacion::create_donacion,
        routes::donacion::update_donacion,
        routes::donacion::delete_donacion
    ),
    components(
        schemas(
            dto::animal_dto::AnimalResponse,
            dto::animal_dto::CreateAnimalDto,
            dto::animal_dto::UpdateAnimalDto,
            dto::especie_dto::EspecieResponse,
            dto::especie_dto::CreateEspecieDto,
            dto::especie_dto::UpdateEspecieDto,
            dto::supervisor_dto::SupervisorResponse,
            dto::supervisor_dto::CreateSupervisorDto,
            dto::supervisor_dto::UpdateSupervisorDto,
            dto::campania_dto::CampaniaResponse,
            dto::campania_dto::CreateCampaniaDto,
            dto::campania_dto::UpdateCampaniaDto,
            dto::causa_urgente_dto::CausaUrgenteResponse,
            dto::causa_urgente_dto::CreateCausaUrgenteDto,
            dto::causa_urgente_dto::UpdateCausaUrgenteDto,
            dto::usuario_dto::UsuarioResponse,
            dto::usuario_dto::CreateUsuarioDto,
            dto::usuario_dto::UpdateUsuarioDto,
            dto::tipo_campania_dto::TipoCampaniaResponse,
            dto::tipo_campania_dto::CreateTipoCampaniaDto,
            dto::tipo_campania_dto::UpdateTipoCampaniaDto,
            dto::voluntario_dto::VoluntarioResponse,
            dto::voluntario_dto::CreateVoluntarioDto,
            dto::voluntario_dto::UpdateVoluntarioDto,
            dto::publicacion_dto::PublicacionResponse,
            dto::publicacion_dto::CreatePublicacionDto,
            dto::publicacion_dto::UpdatePublicacionDto,
            dto::adopcion_dto::AdopcionResponse,
            dto::adopcion_dto::CreateAdopcionDto,
            dto::adopcion_dto::UpdateAdopcionDto,
            dto::refugio_dto::RefugioResponse,
            dto::refugio_dto::CreateRefugioDto,
            dto::refugio_dto::UpdateRefugioDto,
            dto::seguimiento_dto::SeguimientoResponse,
            dto::seguimiento_dto::CreateSeguimientoDto,
            dto::seguimiento_dto::UpdateSeguimientoDto,
            dto::donacion_dto::DonacionResponse,
            dto::donacion_dto::CreateDonacionDto,
            dto::donacion_dto::UpdateDonacionDto,
            domain::models::refugio::Refugio,
            domain::models::refugio::NewRefugio,
            domain::models::refugio::UpdateRefugio,
        )
    ),
    tags(
        (name = "animales", description = "Animal management endpoints"),
        (name = "especies", description = "Species management endpoints"),
        (name = "supervisores", description = "Supervisor management endpoints"),
        (name = "campanias", description = "Campaign management endpoints"),
        (name = "causas_urgentes", description = "Urgent cause management endpoints"),
        (name = "usuarios", description = "User management endpoints"),
        (name = "tipo_campanias", description = "Campaign type management endpoints"),
        (name = "voluntarios", description = "Volunteer management endpoints"),
        (name = "publicaciones", description = "Publication management endpoints"),
        (name = "adopciones", description = "Adoption management endpoints"),
        (name = "refugios", description = "Shelter management endpoints"),
        (name = "seguimientos", description = "Tracking management endpoints"),
        (name = "donaciones", description = "Donation management endpoints")
    ),
    info(
        title = "Love4Pets API", 
        version = "1.0",
        description = "API for managing animals in Love4Pets shelter system"
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL")?;
    let db = Database::connect(&database_url).await?;

    // crea los repositorios de SeaORM (adapter)
    let animal_repo = SeaOrmAnimalRepository::new(db.clone());
    let especie_repo = SeaOrmEspecieRepository::new(db.clone());
    let supervisor_repo = SeaOrmSupervisorRepository::new(db.clone());
    let campania_repo = SeaOrmCampaniaRepository::new(db.clone());
    let causa_urgente_repo = SeaOrmCausaUrgenteRepository::new(db.clone());
    let usuario_repo = SeaOrmUsuarioRepository::new(db.clone());
    let tipo_campania_repo = SeaOrmTipoCampaniaRepository::new(db.clone());
    let voluntario_repo = SeaOrmVoluntarioRepository::new(db.clone());
    let publicacion_repo = SeaOrmPublicacionRepository::new(db.clone());
    let adopcion_repo = SeaOrmAdopcionRepository::new(db.clone());
    let seguimiento_repo = SeaOrmSeguimientoRepository::new(db.clone());
    let donacion_repo = SeaOrmDonacionRepository::new(db.clone());
    // coerciona a trait object
    let animal_repo_arc: Arc<dyn application::ports::animal_repository::AnimalRepository> = Arc::new(animal_repo);
    let especie_repo_arc: Arc<dyn application::ports::especie_repository::EspecieRepository> = Arc::new(especie_repo);
    let supervisor_repo_arc: Arc<dyn application::ports::supervisor_repository::SupervisorRepository> = Arc::new(supervisor_repo);
    let campania_repo_arc: Arc<dyn application::ports::campania_repository::CampaniaRepository> = Arc::new(campania_repo);
    let causa_urgente_repo_arc: Arc<dyn application::ports::causa_urgente_repository::CausaUrgenteRepository> = Arc::new(causa_urgente_repo);
    let usuario_repo_arc: Arc<dyn application::ports::usuario_repository::UsuarioRepository> = Arc::new(usuario_repo);
    let tipo_campania_repo_arc: Arc<dyn application::ports::tipo_campania_repository::TipoCampaniaRepository> = Arc::new(tipo_campania_repo);
    let voluntario_repo_arc: Arc<dyn application::ports::voluntario_repository::VoluntarioRepository> = Arc::new(voluntario_repo);
    let publicacion_repo_arc: Arc<dyn application::ports::publicacion_repository::PublicacionRepository> = Arc::new(publicacion_repo);
    let adopcion_repo_arc: Arc<dyn application::ports::adopcion_repository::AdopcionRepository> = Arc::new(adopcion_repo);
    let refugio_repo_arc: Arc<dyn application::ports::refugio_repository::RefugioRepository> = Arc::new(SeaOrmRefugioRepository::new(db.clone()));
    let seguimiento_repo_arc: Arc<dyn application::ports::seguimiento_repository::SeguimientoRepository> = Arc::new(seguimiento_repo);
    let donacion_repo_arc: Arc<dyn application::ports::donacion_repository::DonacionRepository> = Arc::new(donacion_repo);

    // crea los services (usecases)
    let animal_service = AnimalService::new(animal_repo_arc.clone());
    let especie_service = EspecieService::new(especie_repo_arc.clone());
    let supervisor_service = SupervisorService::new(supervisor_repo_arc.clone());
    let campania_service = CampaniaService::new(campania_repo_arc.clone());
    let causa_urgente_service = CausaUrgenteService::new(causa_urgente_repo_arc.clone());
    let usuario_service = UsuarioService::new(usuario_repo_arc.clone());
    let tipo_campania_service = TipoCampaniaService::new(tipo_campania_repo_arc.clone());
    let voluntario_service = VoluntarioService::new(voluntario_repo_arc.clone());
    let publicacion_service = PublicacionService::new(publicacion_repo_arc.clone());
    let adopcion_service = AdopcionService::new(adopcion_repo_arc.clone());
    let refugio_service = RefugioService::new(refugio_repo_arc.clone());
    let seguimiento_service = SeguimientoService::new(seguimiento_repo_arc.clone());
    let donacion_service = DonacionService::new(donacion_repo_arc.clone());
    
    let app_state = AppState {
        animal_service: Arc::new(animal_service),
        especie_service: Arc::new(especie_service),
        supervisor_service: Arc::new(supervisor_service),
        campania_service: Arc::new(campania_service),
        causa_urgente_service: Arc::new(causa_urgente_service),
        usuario_service: Arc::new(usuario_service),
        tipo_campania_service: Arc::new(tipo_campania_service),
        voluntario_service: Arc::new(voluntario_service),
        publicacion_service: Arc::new(publicacion_service),
        adopcion_service: Arc::new(adopcion_service),
        refugio_service: Arc::new(refugio_service),
        seguimiento_service: Arc::new(seguimiento_service),
        donacion_service: Arc::new(donacion_service),
    };
    let shared = Arc::new(app_state);

    let app = Router::new()
        .route("/animals", get(routes::animal::get_animals).post(routes::animal::create_animal))
        .route("/animals/{id}",
            get(routes::animal::get_animal_by_id)
            .put(routes::animal::update_animal)
            .delete(routes::animal::delete_animal)
        )
        .route("/especies", get(routes::especie::get_especies).post(routes::especie::create_especie))
        .route("/especies/{id}",
            get(routes::especie::get_especie_by_id)
            .put(routes::especie::update_especie)
            .delete(routes::especie::delete_especie)
        )

        .route("/supervisores", get(routes::supervisor::get_supervisors).post(routes::supervisor::create_supervisor))
        .route("/supervisores/{id}",
            get(routes::supervisor::get_supervisor_by_id)
            .put(routes::supervisor::update_supervisor)
            .delete(routes::supervisor::delete_supervisor)
        )
        .route("/campanias", get(routes::campania::get_campanias).post(routes::campania::create_campania))
        .route("/campanias/{id}",
            get(routes::campania::get_campania_by_id)
            .put(routes::campania::update_campania)
            .delete(routes::campania::delete_campania)
        )
        .route("/causas_urgentes", get(routes::causa_urgente::get_causas_urgentes).post(routes::causa_urgente::create_causa_urgente))
        .route("/causas_urgentes/{id}",
            get(routes::causa_urgente::get_causa_urgente_by_id)
            .put(routes::causa_urgente::update_causa_urgente)
            .delete(routes::causa_urgente::delete_causa_urgente)
        )
        .route("/usuarios", get(routes::usuario::get_usuarios).post(routes::usuario::create_usuario))
        .route("/usuarios/{id}",
            get(routes::usuario::get_usuario_by_id)
            .put(routes::usuario::update_usuario)
            .delete(routes::usuario::delete_usuario)
        )
        .route("/tipo_campanias", get(routes::tipo_campania::get_tipo_campanias).post(routes::tipo_campania::create_tipo_campania))
        .route("/tipo_campanias/{id}",
            get(routes::tipo_campania::get_tipo_campania_by_id)
            .put(routes::tipo_campania::update_tipo_campania)
            .delete(routes::tipo_campania::delete_tipo_campania)
        )
        .route("/voluntarios", get(routes::voluntario::list_voluntarios).post(routes::voluntario::create_voluntario))
        .route("/voluntarios/{id}",
            get(routes::voluntario::find_by_id)
            .put(routes::voluntario::update_voluntario)
            .delete(routes::voluntario::delete_voluntario)
        )
        .route("/publicaciones", get(routes::publicacion::get_publicaciones).post(routes::publicacion::create_publicacion))
        .route("/publicaciones/{id}",
            get(routes::publicacion::get_publicacion_by_id)
            .put(routes::publicacion::update_publicacion)
            .delete(routes::publicacion::delete_publicacion)
        )
        .route("/adopciones", get(routes::adopcion::list_adopciones).post(routes::adopcion::create_adopcion))
        .route("/adopciones/{id}",
            get(routes::adopcion::get_adopcion_by_id)
            .put(routes::adopcion::update_adopcion)
            .delete(routes::adopcion::delete_adopcion)
        )
        .route("/refugios", get(routes::refugio::get_refugios).post(routes::refugio::create_refugio))
        .route("/refugios/{id}",
            get(routes::refugio::get_refugio_by_id)
            .put(routes::refugio::update_refugio)
            .delete(routes::refugio::delete_refugio)
        )
        .route("/seguimientos", get(routes::seguimiento::get_seguimientos).post(routes::seguimiento::create_seguimiento))
        .route("/seguimientos/{id}",
            get(routes::seguimiento::get_seguimiento_by_id)
            .put(routes::seguimiento::update_seguimiento)
            .delete(routes::seguimiento::delete_seguimiento)
        )
        .route("/donaciones", get(routes::donacion::get_donaciones).post(routes::donacion::create_donacion))
        .route("/donaciones/{id}",
            get(routes::donacion::get_donacion_by_id)
            .put(routes::donacion::update_donacion)
            .delete(routes::donacion::delete_donacion)
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))
        .with_state(shared)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
                .allow_headers(Any)
                .allow_credentials(false)
        );


    println!("Server running at http://localhost:8080");
    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
