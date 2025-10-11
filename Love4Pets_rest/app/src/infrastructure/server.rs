use axum::{Router, http::Method};
use tower_http::cors::{CorsLayer, Any};
use std::sync::Arc;

use crate::state::AppState;
use crate::api::router::create_api_router;

/// Crea la aplicación Axum con todas las configuraciones
pub fn create_app(state: Arc<AppState>) -> Router {
    create_api_router()
        .with_state(state)
        .layer(create_cors_layer())
}

/// Configura CORS para permitir peticiones desde cualquier origen
fn create_cors_layer() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any)
        .allow_credentials(false)
}
