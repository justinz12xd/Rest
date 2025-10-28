use utoipa::OpenApi;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use crate::dto;
use super::handlers;

/// Documentación OpenAPI de la API de Love4Pets
#[derive(OpenApi)]
#[openapi(
    paths(
        // Rutas de Animales
        handlers::animal::get_animals,
        handlers::animal::get_animal_by_id,
        handlers::animal::create_animal,
        handlers::animal::update_animal,
        handlers::animal::delete_animal,
        
        // Rutas de Especies
        handlers::especie::get_especies,
        handlers::especie::get_especie_by_id,
        handlers::especie::create_especie,
        handlers::especie::update_especie,
        handlers::especie::delete_especie,
        
        // Rutas de Supervisores
        handlers::supervisor::get_supervisors,
        handlers::supervisor::get_supervisor_by_id,
        handlers::supervisor::create_supervisor,
        handlers::supervisor::update_supervisor,
        handlers::supervisor::delete_supervisor,
        
        // Rutas de Campañas
        handlers::campania::get_campanias,
        handlers::campania::get_campania_by_id,
        handlers::campania::create_campania,
        handlers::campania::update_campania,
        handlers::campania::delete_campania,
        
        // Rutas de Causas Urgentes
        handlers::causa_urgente::get_causas_urgentes,
        handlers::causa_urgente::get_causa_urgente_by_id,
        handlers::causa_urgente::create_causa_urgente,
        handlers::causa_urgente::update_causa_urgente,
        handlers::causa_urgente::delete_causa_urgente,
        
        // Rutas de Usuarios
        handlers::usuario::get_usuarios,
        handlers::usuario::get_usuario_by_id,
        handlers::usuario::create_usuario,
        handlers::usuario::update_usuario,
        handlers::usuario::delete_usuario,
        
        // Rutas de Tipo de Campañas
        handlers::tipo_campania::get_tipo_campanias,
        handlers::tipo_campania::get_tipo_campania_by_id,
        handlers::tipo_campania::create_tipo_campania,
        handlers::tipo_campania::update_tipo_campania,
        handlers::tipo_campania::delete_tipo_campania,
        
        // Rutas de Voluntarios
        handlers::voluntario::list_voluntarios,
        handlers::voluntario::find_by_id,
        handlers::voluntario::create_voluntario,
        handlers::voluntario::update_voluntario,
        handlers::voluntario::delete_voluntario,
        
        // Rutas de Publicaciones
        handlers::publicacion::get_publicaciones,
        handlers::publicacion::get_publicacion_by_id,
        handlers::publicacion::create_publicacion,
        handlers::publicacion::update_publicacion,
        handlers::publicacion::delete_publicacion,
        
        // Rutas de Adopciones
        handlers::adopcion::list_adopciones,
        handlers::adopcion::get_adopcion_by_id,
        handlers::adopcion::create_adopcion,
        handlers::adopcion::update_adopcion,
        handlers::adopcion::delete_adopcion,
        
        // Rutas de Refugios
        handlers::refugio::get_refugios,
        handlers::refugio::get_refugio_by_id,
        handlers::refugio::create_refugio,
        handlers::refugio::update_refugio,
        handlers::refugio::delete_refugio,
        
        // Rutas de Autenticación
        handlers::auth::login,
        handlers::auth::register,
        handlers::auth::me,
        
        // Rutas de Gestión de Refugios
        handlers::refugio::get_pending_animals,
        handlers::refugio::adopt_animal,
        handlers::refugio::get_adoption_requests,
        handlers::refugio::accept_adoption,
        handlers::refugio::reject_adoption,
        
        // Rutas de Seguimientos
        handlers::seguimiento::get_seguimientos,
        handlers::seguimiento::get_seguimiento_by_id,
        handlers::seguimiento::create_seguimiento,
        handlers::seguimiento::update_seguimiento,
        handlers::seguimiento::delete_seguimiento,
        
        // Rutas de Donaciones
        handlers::donacion::get_donaciones,
        handlers::donacion::get_donacion_by_id,
        handlers::donacion::create_donacion,
        handlers::donacion::update_donacion,
        handlers::donacion::delete_donacion,
        
        // Rutas de Pagos
        handlers::pago::init_payment,
        handlers::pago::get_pago_by_id,
        handlers::pago::create_pago,
        handlers::pago::update_pago,
        handlers::pago::delete_pago,
        
        // Rutas de Storage
        handlers::storage::upload_file,
        handlers::storage::delete_file,
        handlers::storage::list_files,
        handlers::storage::get_public_url,
        handlers::storage::create_bucket
    ),
    components(
        schemas(
            // Schemas de Animales
            dto::animal_dto::AnimalResponse,
            dto::animal_dto::CreateAnimalDto,
            dto::animal_dto::UpdateAnimalDto,
            
            // Schemas de Especies
            dto::especie_dto::EspecieResponse,
            dto::especie_dto::CreateEspecieDto,
            dto::especie_dto::UpdateEspecieDto,
            
            // Schemas de Supervisores
            dto::supervisor_dto::SupervisorResponse,
            dto::supervisor_dto::CreateSupervisorDto,
            dto::supervisor_dto::UpdateSupervisorDto,
            
            // Schemas de Campañas
            dto::campania_dto::CampaniaResponse,
            dto::campania_dto::CreateCampaniaDto,
            dto::campania_dto::UpdateCampaniaDto,
            
            // Schemas de Causas Urgentes
            dto::causa_urgente_dto::CausaUrgenteResponse,
            dto::causa_urgente_dto::CreateCausaUrgenteDto,
            dto::causa_urgente_dto::UpdateCausaUrgenteDto,
            
            // Schemas de Usuarios
            dto::usuario_dto::UsuarioResponse,
            dto::usuario_dto::CreateUsuarioDto,
            dto::usuario_dto::UpdateUsuarioDto,
            
            // Schemas de Tipo de Campañas
            dto::tipo_campania_dto::TipoCampaniaResponse,
            dto::tipo_campania_dto::CreateTipoCampaniaDto,
            dto::tipo_campania_dto::UpdateTipoCampaniaDto,
            
            // Schemas de Voluntarios
            dto::voluntario_dto::VoluntarioResponse,
            dto::voluntario_dto::CreateVoluntarioDto,
            dto::voluntario_dto::UpdateVoluntarioDto,
            
            // Schemas de Publicaciones
            dto::publicacion_dto::PublicacionResponse,
            dto::publicacion_dto::CreatePublicacionDto,
            dto::publicacion_dto::UpdatePublicacionDto,
            
            // Schemas de Adopciones
            dto::adopcion_dto::AdopcionResponse,
            dto::adopcion_dto::CreateAdopcionDto,
            dto::adopcion_dto::UpdateAdopcionDto,
            
            // Schemas de Refugios
            dto::refugio_dto::RefugioResponse,
            dto::refugio_dto::CreateRefugioDto,
            dto::refugio_dto::UpdateRefugioDto,
            
            // Schemas de Seguimientos
            dto::seguimiento_dto::SeguimientoResponse,
            dto::seguimiento_dto::CreateSeguimientoDto,
            dto::seguimiento_dto::UpdateSeguimientoDto,
            
            // Schemas de Donaciones
            dto::donacion_dto::DonacionResponse,
            dto::donacion_dto::CreateDonacionDto,
            dto::donacion_dto::UpdateDonacionDto,
            
            // Schemas de Pagos
            dto::pago_dto::InitPaymentRequest,
            dto::pago_dto::InitPaymentResponse,
            dto::pago_dto::PagoResponse,
            dto::pago_dto::CreatePagoDto,
            dto::pago_dto::UpdatePagoDto,
            
            // Schemas de Storage
            dto::storage_dto::FileUploadResponse,
            dto::storage_dto::FileMetadata,
            dto::storage_dto::FileListResponse,
            dto::storage_dto::BucketCreateRequest,
            dto::storage_dto::ErrorResponse,
            
            // Schemas de Autenticación
            dto::auth_dto::LoginRequest,
            dto::auth_dto::RegisterRequest,
            dto::auth_dto::AuthResponse,
            dto::auth_dto::UserInfo,
            dto::auth_dto::UserRole,
            
            // Domain models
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
        (name = "auth", description = "Authentication endpoints - Login, Register, User info"),
        (name = "Gestión de Refugios", description = "Shelter management endpoints - Animals, Adoption requests"),
        (name = "seguimientos", description = "Tracking management endpoints"),
        (name = "donaciones", description = "Donation management endpoints"),
        (name = "pagos", description = "Payment management endpoints"),
        (name = "Storage", description = "File storage management endpoints")
    ),
    modifiers(&SecurityAddon),
    info(
        title = "Love4Pets API", 
        version = "1.0",
        description = "API for managing animals in Love4Pets shelter system"
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build()
                ),
            )
        }
    }
}