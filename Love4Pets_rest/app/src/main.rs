use axum::{Router, routing::{get, post, put, delete}};
use dotenvy::dotenv;
use sea_orm::Database;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use adapter::repositories::animal_repo_seaorm::SeaOrmAnimalRepository;
use adapter::repositories::especie_repo_seaorm::SeaOrmEspecieRepository;
use adapter::repositories::supervisor_repo_seaorm::SeaOrmSupervisorRepository;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
use application::services::supervisor_service::SupervisorService;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod state;
mod dto {
    pub mod animal_dto;
    pub mod especie_dto;
    pub mod supervisor_dto;
}
mod routes {
    pub mod animal;
    pub mod especie;
    pub mod supervisor;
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
        routes::supervisor::delete_supervisor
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
            domain::models::animal::Animal,
            domain::models::animal::NewAnimal,
            domain::models::animal::UpdateAnimal
        )
    ),
    tags(
        (name = "animals", description = "Animal management endpoints"),
        (name = "especies", description = "Species management endpoints"),
        (name = "supervisores", description = "Supervisor management endpoints")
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

    // crea el repositorio de SeaORM (adapter)
    let animal_repo = SeaOrmAnimalRepository::new(db.clone());
    let especie_repo = SeaOrmEspecieRepository::new(db.clone());
    let supervisor_repo = SeaOrmSupervisorRepository::new(db.clone());
    
    // coerciona a trait object
    let animal_repo_arc: std::sync::Arc<dyn application::ports::animal_repository::AnimalRepository> = Arc::new(animal_repo);
    let especie_repo_arc: std::sync::Arc<dyn application::ports::especie_repository::EspecieRepository> = Arc::new(especie_repo);
    let supervisor_repo_arc: std::sync::Arc<dyn application::ports::supervisor_repository::SupervisorRepository> = Arc::new(supervisor_repo);

    // crea los services (usecases)
    let animal_service = AnimalService::new(animal_repo_arc.clone());
    let especie_service = EspecieService::new(especie_repo_arc.clone());
    let supervisor_service = SupervisorService::new(supervisor_repo_arc.clone());
    
    let app_state = AppState {
        animal_service: Arc::new(animal_service),
        especie_service: Arc::new(especie_service),
        supervisor_service: Arc::new(supervisor_service),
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
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))

        .with_state(shared)
        .layer(CorsLayer::new().allow_origin(Any));

    println!("Server running at http://localhost:8080");
    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
