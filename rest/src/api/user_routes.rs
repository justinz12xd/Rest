use axum::{Router, routing::get};

async fn health() -> &'static str {"ok"}

pub fn user_routes() -> Router {
    Router::new().route("/users/health", get(health))
}
