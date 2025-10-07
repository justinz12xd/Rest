use axum::{Router, routing::get};
use dotenvy::dotenv;
use sea_orm::Database;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use adapter::repositories::animal_repo_seaorm::SeaOrmAnimalRepository;
use adapter::repositories::especie_repo_seaorm::SeaOrmEspecieRepository;
use adapter::repositories::compania_repo_seaorm::SeaOrmCampaniaRepository;
use application::services::animal_service::AnimalService;
use application::services::especie_service::EspecieService;
use application::services::campania_service::CampaniaService;

use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod state;
mod dto {
    pub mod animal_dto;
    pub mod especie_dto;
    pub mod campania_dto;
}
mod routes {
    pub mod animal;
    pub mod especie;
    pub mod campania;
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
        routes::especie::delete_especie
        routes::animal::delete_animal,
        routes::campania::get_campanias,
        routes::campania::get_campania_by_id,
        routes::campania::create_campania,
        routes::campania::update_campania,
        routes::campania::delete_campania
    ),
    components(
        schemas(
            dto::animal_dto::AnimalResponse,
            dto::animal_dto::CreateAnimalDto,
            dto::animal_dto::UpdateAnimalDto,
            dto::especie_dto::EspecieResponse,
            dto::especie_dto::CreateEspecieDto,
            dto::especie_dto::UpdateEspecieDto,
            dto::campania_dto::CampaniaResponse,
            dto::campania_dto::CreateCampaniaDto,
            dto::campania_dto::UpdateCampaniaDto,
            domain::models::animal::Animal,
            domain::models::animal::NewAnimal,
            domain::models::animal::UpdateAnimal,
            domain::models::campania::Campania,
            domain::models::campania::NewCampania,
            domain::models::campania::UpdateCampania
        )
    ),
    tags(
        (name = "animals", description = "Animal management endpoints"),
        (name = "especies", description = "Species management endpoints")
        (name = "animals", description = "Animal management endpoints"),
        (name = "campanias", description = "Campaign management endpoints")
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
    
    let animal_repo = SeaOrmAnimalRepository::new(db.clone());
    let campania_repo = SeaOrmCampaniaRepository::new(db.clone());
    
    // coerciona a trait object
    let animal_repo_arc: std::sync::Arc<dyn application::ports::animal_repository::AnimalRepository> = Arc::new(animal_repo);
    let especie_repo_arc: std::sync::Arc<dyn application::ports::especie_repository::EspecieRepository> = Arc::new(especie_repo);
    let animal_repo_arc: std::sync::Arc<dyn application::ports::animal_repository::AnimalRepository> = Arc::new(animal_repo);
    let campania_repo_arc: std::sync::Arc<dyn application::ports::campania_repository::CampaniaRepository> = Arc::new(campania_repo);

    // crea los services (usecases)
    let animal_service = AnimalService::new(animal_repo_arc.clone());
    let especie_service = EspecieService::new(especie_repo_arc.clone());
    
    // crea el service (usecase)
    let animal_service = AnimalService::new(animal_repo_arc.clone());
    let campania_service = CampaniaService::new(campania_repo_arc.clone());
    
    let app_state = AppState {
        animal_service: Arc::new(animal_service),
        especie_service: Arc::new(especie_service),
        animal_service: Arc::new(animal_service),
        campania_service: Arc::new(campania_service),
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
        .route("/campanias", get(routes::campania::get_campanias).post(routes::campania::create_campania))
        .route("/campanias/{id}",
            get(routes::campania::get_campania_by_id)
            .put(routes::campania::update_campania)
            .delete(routes::campania::delete_campania)
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))

        .with_state(shared)
        .layer(CorsLayer::new().allow_origin(Any));

    println!("Server running at http://localhost:8080");
    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
