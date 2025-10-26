use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::handlers;
use crate::state::AppState;
use crate::api::openapi::ApiDoc;

/// Crea el router principal con todas las rutas de la API
pub fn create_api_router() -> Router<std::sync::Arc<AppState>> {
    Router::new()
        // ==================== RUTAS DE AUTENTICACIÓN ====================
        .route("/auth/login",
            axum::routing::post(handlers::auth::login)
        )
        .route("/auth/register",
            axum::routing::post(handlers::auth::register)
        )
        .route("/auth/me",
            get(handlers::auth::me)
        )
        
        // ==================== RUTAS DE ANIMALES ====================
        .route("/animals", 
            get(handlers::animal::get_animals)
            .post(handlers::animal::create_animal)
        )
        .route("/animals/{id}",
            get(handlers::animal::get_animal_by_id)
            .put(handlers::animal::update_animal)
            .delete(handlers::animal::delete_animal)
        )
        
        // Rutas de Especies
        .route("/especies", 
            get(handlers::especie::get_especies)
            .post(handlers::especie::create_especie)
        )
        .route("/especies/{id}",
            get(handlers::especie::get_especie_by_id)
            .put(handlers::especie::update_especie)
            .delete(handlers::especie::delete_especie)
        )
        
        // Rutas de Supervisores
        .route("/supervisores", 
            get(handlers::supervisor::get_supervisors)
            .post(handlers::supervisor::create_supervisor)
        )
        .route("/supervisores/{id}",
            get(handlers::supervisor::get_supervisor_by_id)
            .put(handlers::supervisor::update_supervisor)
            .delete(handlers::supervisor::delete_supervisor)
        )
        
        // Rutas de Campañas
        .route("/campanias", 
            get(handlers::campania::get_campanias)
            .post(handlers::campania::create_campania)
        )
        .route("/campanias/{id}",
            get(handlers::campania::get_campania_by_id)
            .put(handlers::campania::update_campania)
            .delete(handlers::campania::delete_campania)
        )
        
        // Rutas de Causas Urgentes
        .route("/causas_urgentes", 
            get(handlers::causa_urgente::get_causas_urgentes)
            .post(handlers::causa_urgente::create_causa_urgente)
        )
        .route("/causas_urgentes/{id}",
            get(handlers::causa_urgente::get_causa_urgente_by_id)
            .put(handlers::causa_urgente::update_causa_urgente)
            .delete(handlers::causa_urgente::delete_causa_urgente)
        )
        
        // Rutas de Usuarios
        .route("/usuarios", 
            get(handlers::usuario::get_usuarios)
            .post(handlers::usuario::create_usuario)
        )
        .route("/usuarios/{id}",
            get(handlers::usuario::get_usuario_by_id)
            .put(handlers::usuario::update_usuario)
            .delete(handlers::usuario::delete_usuario)
        )
        
        // Rutas de Tipo de Campañas
        .route("/tipo_campanias", 
            get(handlers::tipo_campania::get_tipo_campanias)
            .post(handlers::tipo_campania::create_tipo_campania)
        )
        .route("/tipo_campanias/{id}",
            get(handlers::tipo_campania::get_tipo_campania_by_id)
            .put(handlers::tipo_campania::update_tipo_campania)
            .delete(handlers::tipo_campania::delete_tipo_campania)
        )
        
        // Rutas de Voluntarios
        .route("/voluntarios", 
            get(handlers::voluntario::list_voluntarios)
            .post(handlers::voluntario::create_voluntario)
        )
        .route("/voluntarios/{id}",
            get(handlers::voluntario::find_by_id)
            .put(handlers::voluntario::update_voluntario)
            .delete(handlers::voluntario::delete_voluntario)
        )
        
        // Rutas de Publicaciones
        .route("/publicaciones", 
            get(handlers::publicacion::get_publicaciones)
            .post(handlers::publicacion::create_publicacion)
        )
        .route("/publicaciones/{id}",
            get(handlers::publicacion::get_publicacion_by_id)
            .put(handlers::publicacion::update_publicacion)
            .delete(handlers::publicacion::delete_publicacion)
        )
        
        // Rutas de Adopciones
        .route("/adopciones", 
            get(handlers::adopcion::list_adopciones)
            .post(handlers::adopcion::create_adopcion)
        )
        .route("/adopciones/{id}",
            get(handlers::adopcion::get_adopcion_by_id)
            .put(handlers::adopcion::update_adopcion)
            .delete(handlers::adopcion::delete_adopcion)
        )
        
        // Rutas de Refugios
        .route("/refugios", 
            get(handlers::refugio::get_refugios)
            .post(handlers::refugio::create_refugio)
        )
        .route("/refugios/{id}",
            get(handlers::refugio::get_refugio_by_id)
            .put(handlers::refugio::update_refugio)
            .delete(handlers::refugio::delete_refugio)
        )
        
        // ==================== RUTAS DE GESTIÓN DE REFUGIOS ====================
        .route("/refugio/animals-pending",
            get(handlers::refugio::get_pending_animals)
        )
        .route("/refugio/adopt-animal/{id}",
            axum::routing::post(handlers::refugio::adopt_animal)
        )
        .route("/refugio/adoption-requests",
            get(handlers::refugio::get_adoption_requests)
        )
        .route("/refugio/adoption-requests/{id}/accept",
            axum::routing::put(handlers::refugio::accept_adoption)
        )
        .route("/refugio/adoption-requests/{id}/reject",
            axum::routing::put(handlers::refugio::reject_adoption)
        )
        
        // Rutas de Seguimientos
        .route("/seguimientos", 
            get(handlers::seguimiento::get_seguimientos)
            .post(handlers::seguimiento::create_seguimiento)
        )
        .route("/seguimientos/{id}",
            get(handlers::seguimiento::get_seguimiento_by_id)
            .put(handlers::seguimiento::update_seguimiento)
            .delete(handlers::seguimiento::delete_seguimiento)
        )
        
        // Rutas de Donaciones
        .route("/donaciones", 
            get(handlers::donacion::get_donaciones)
            .post(handlers::donacion::create_donacion)
        )
        .route("/donaciones/{id}",
            get(handlers::donacion::get_donacion_by_id)
            .put(handlers::donacion::update_donacion)
            .delete(handlers::donacion::delete_donacion)
        )
        
        // Rutas de Pagos
        .route("/pagos/init", 
            axum::routing::post(handlers::pago::init_payment)
        )
        .route("/pagos/donacion/{donacion_id}",
            get(handlers::pago::get_pagos_by_donacion)
        )
        .route("/pagos", 
            get(handlers::pago::list_pagos)
            .post(handlers::pago::create_pago)
        )
        .route("/pagos/{id}",
            get(handlers::pago::get_pago_by_id)
            .put(handlers::pago::update_pago)
            .delete(handlers::pago::delete_pago)
        )
        
        // Rutas de Storage
        .route("/storage/upload",
            axum::routing::post(handlers::storage::upload_file)
        )
        .route("/storage/list",
            get(handlers::storage::list_files)
        )
        .route("/storage/buckets",
            axum::routing::post(handlers::storage::create_bucket)
        )
        .route("/storage/delete",
            axum::routing::delete(handlers::storage::delete_file)
        )
        .route("/storage/url",
            get(handlers::storage::get_public_url)
        )
        
        // Swagger UI
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-doc/openapi.json", ApiDoc::openapi())
        )
}
