use axum::{Router, routing::{get}}; // solo get y luego añadimos métodos encadenados
use dotenvy::dotenv;
use sea_orm::Database;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use adapter::repositories::animal_repo_seaorm::SeaOrmAnimalRepository;
use application::services::animal_service::AnimalService;
use crate::state::AppState;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;


mod handlers {
    pub mod animal_handler;
}
mod state;
mod dto {
    pub mod animal_dto;
}
mod routes;
mod models;

#[derive(OpenApi)]
#[openapi(
    paths(routes::animal::get_animals),
    components(schemas(models::animal::Animal)),
    info(title = "Animal API", version = "1.0")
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
        .route("/animals", get(handlers::animal_handler::list).post(handlers::animal_handler::create))
        .route("/animals/{id}", get(handlers::animal_handler::get).put(handlers::animal_handler::update).delete(handlers::animal_handler::delete))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))

        .with_state(shared)
        .layer(CorsLayer::new().allow_origin(Any));

    println!("Server running at http://localhost:8080");
    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
