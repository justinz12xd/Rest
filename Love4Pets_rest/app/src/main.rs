use axum::{Router, routing::{get, post, put, delete}};
use dotenvy::dotenv;
use sea_orm::Database;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use adapter::repositories::animal_repo_seaorm::SeaOrmAnimalRepository;
use application::services::animal_service::AnimalService;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod state;
mod dto {
    pub mod animal_dto;
}
mod routes {
    pub mod animal;
}

use crate::state::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::animal::get_animals,
        routes::animal::get_animal_by_id,
        routes::animal::create_animal,
        routes::animal::update_animal,
        routes::animal::delete_animal
    ),
    components(
        schemas(
            dto::animal_dto::AnimalResponse,
            dto::animal_dto::CreateAnimalDto,
            dto::animal_dto::UpdateAnimalDto,
            domain::models::animal::Animal,
            domain::models::animal::NewAnimal,
            domain::models::animal::UpdateAnimal
        )
    ),
    tags(
        (name = "animals", description = "Animal management endpoints")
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
    let repo = SeaOrmAnimalRepository::new(db);
    // coerciona a trait object
    let repo_arc: std::sync::Arc<dyn application::ports::animal_repository::AnimalRepository> = Arc::new(repo);

    // crea el service (usecase)
    let service = AnimalService::new(repo_arc.clone());
    let app_state = AppState {
        animal_service: Arc::new(service),
    };
    let shared = Arc::new(app_state);

    let app = Router::new()
        .route("/animals", get(routes::animal::get_animals).post(routes::animal::create_animal))
        .route("/animals/{id}", 
            get(routes::animal::get_animal_by_id)
            .put(routes::animal::update_animal)
            .delete(routes::animal::delete_animal)
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))

        .with_state(shared)
        .layer(CorsLayer::new().allow_origin(Any));

    println!("Server running at http://localhost:8080");
    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
