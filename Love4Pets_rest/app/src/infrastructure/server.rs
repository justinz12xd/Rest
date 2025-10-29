use axum::{Router, http::Method, middleware, extract::{Request, State}, middleware::Next};
use tower_http::cors::{CorsLayer, Any};
use tower_http::trace::{TraceLayer, DefaultMakeSpan, DefaultOnResponse};
use tower_http::LatencyUnit;
use std::sync::Arc;

use crate::state::AppState;
use crate::api::router::create_api_router;
use crate::auth::middleware::{auth_middleware, AuthError};

/// Crea la aplicación Axum con todas las configuraciones
pub fn create_app(state: Arc<AppState>) -> Router {
    create_api_router()
        .layer(middleware::from_fn_with_state(
            state.clone(),
            conditional_auth_middleware
        ))
        .with_state(state)
        .layer(create_cors_layer())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().include_headers(false))
                .on_response(
                    DefaultOnResponse::new()
                        .include_headers(false)
                        .latency_unit(LatencyUnit::Millis)
                )
        )
}

/// Middleware condicional que solo aplica autenticación a rutas protegidas
async fn conditional_auth_middleware(
    State(state): State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Result<axum::response::Response, AuthError> {
    let path = req.uri().path();
    let method = req.method();
    
    // Rutas completamente públicas (cualquier método)
    let public_paths = [
        "/auth/login",
        "/auth/register",
        "/swagger-ui",
        "/api-doc",
    ];
    
    // Si es una ruta pública, permitir sin autenticación
    if public_paths.iter().any(|p| path.starts_with(p)) {
        return Ok(next.run(req).await);
    }
    
    // Rutas públicas solo para GET
    let public_get_paths = [
        "/animals",
        "/especies",
        "/campanias",
        "/causas_urgentes",
        "/publicaciones",
        "/refugios",
        "/tipo_campanias",
    ];
    
    // Si es un GET a una ruta pública GET, permitir sin autenticación
    if method == Method::GET && public_get_paths.iter().any(|p| path.starts_with(p)) {
        return Ok(next.run(req).await);
    }
    
    // Todas las demás rutas requieren autenticación
    auth_middleware(State(state), req, next).await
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
