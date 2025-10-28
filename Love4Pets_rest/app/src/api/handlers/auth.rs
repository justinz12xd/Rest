use axum::{
    extract::{Extension, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use crate::state::AppState;
use crate::auth::AuthUser;
use crate::dto::auth_dto::{
    LoginRequest, RegisterRequest, AuthResponse, UserInfo, UserRole
};
use domain::models::NewUsuario;
use uuid::Uuid;

/// POST /auth/login - Login con email y password
#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials")
    ),
    tag = "auth"
)]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    println!("🔐 Login attempt for email: {}", payload.email);
    
    // Buscar usuario por email
    let usuario = state
        .usuario_service
        .find_by_email(&payload.email)
        .await
        .map_err(|e| {
            // Si el usuario no existe, retornar 401 (no 500)
            match e {
                application::error::AppError::NotFound(_) => {
                    println!("❌ Usuario no encontrado: {}", payload.email);
                    (StatusCode::UNAUTHORIZED, "Invalid email or password".to_string())
                }
                _ => {
                    println!("❌ Database error: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e))
                }
            }
        })?;
    
    println!("✅ Usuario encontrado: {}", usuario.email);
    
    println!("✅ Usuario encontrado: {}", usuario.email);
    
    // Verificar password con bcrypt
    println!("🔍 Verificando contraseña...");
    let valid = bcrypt::verify(&payload.password, &usuario.contrasenia)
        .map_err(|e| {
            println!("❌ Error en verificación de password: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Password verification error: {}", e))
        })?;
    
    if !valid {
        println!("❌ Contraseña incorrecta para: {}", payload.email);
        return Err((StatusCode::UNAUTHORIZED, "Invalid email or password".to_string()));
    }
    
    println!("✅ Contraseña correcta");
    
    // Generar token JWT
    let token = state
        .jwt_validator
        .create_token(
            &usuario.id_usuario.to_string(), 
            Some(&usuario.email), 
            usuario.rol.as_deref()
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Token generation error: {}", e)))?;
    
    // Convertir rol
    let role = match usuario.rol.as_deref() {
        Some("admin") => UserRole::Admin,
        Some("refugio") => UserRole::Refugio,
        _ => UserRole::Normal,
    };
    
    Ok(Json(AuthResponse {
        user: UserInfo {
            id_usuario: usuario.id_usuario,
            nombre: usuario.nombre,
            email: usuario.email,
            rol: role,
            telefono: usuario.telefono,
            direccion: usuario.direccion,
            fecha_registro: usuario.fecha_registro.map(|d| d.to_string()),
            id_refugio: usuario.id_refugio,
        },
        token,
    }))
}

/// POST /auth/register - Registro de nuevo usuario
#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully", body = AuthResponse),
        (status = 400, description = "User already exists or validation error")
    ),
    tag = "auth"
)]
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, String)> {
    println!("📝 Register attempt for email: {}", payload.email);
    
    // Verificar si el usuario ya existe
    match state.usuario_service.find_by_email(&payload.email).await {
        Ok(_) => {
            println!("❌ Usuario ya existe: {}", payload.email);
            return Err((StatusCode::BAD_REQUEST, "User with this email already exists".to_string()));
        }
        Err(e) if !matches!(e, application::error::AppError::NotFound(_)) => {
            println!("❌ Database error checking user: {}", e);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)));
        }
        _ => {
            println!("✅ Email disponible: {}", payload.email);
        } // Usuario no encontrado, podemos continuar
    }
    
    println!("🔐 Hasheando contraseña...");
    // Hashear password con bcrypt
    let hashed_password = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|e| {
            println!("❌ Error hasheando password: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Password hashing error: {}", e))
        })?;
    
    println!("💾 Creando usuario en base de datos...");
    
    // Crear nuevo usuario
    let new_usuario = domain::models::usuario::NewUsuario {
        nombre: payload.nombre.clone(),
        email: payload.email.clone(),
        contrasenia: hashed_password,
        telefono: payload.telefono.clone(),
        direccion: payload.direccion.clone(),
        rol: Some("normal".to_string()),
        id_refugio: None,
    };
    
    let usuario = state
        .usuario_service
        .create(new_usuario)
        .await
        .map_err(|e| {
            println!("❌ Error creando usuario: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to create user: {}", e))
        })?;
    
    println!("✅ Usuario creado exitosamente: {} (ID: {})", usuario.email, usuario.id_usuario);
    
    // Generar token JWT
    let token = state
        .jwt_validator
        .create_token(
            &usuario.id_usuario.to_string(), 
            Some(&usuario.email), 
            usuario.rol.as_deref()
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Token generation error: {}", e)))?;
    
    // Convertir rol
    let role = match usuario.rol.as_deref() {
        Some("admin") => UserRole::Admin,
        Some("refugio") => UserRole::Refugio,
        _ => UserRole::Normal,
    };
    
    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            user: UserInfo {
                id_usuario: usuario.id_usuario,
                nombre: usuario.nombre,
                email: usuario.email,
                rol: role,
                telefono: usuario.telefono,
                direccion: usuario.direccion,
                fecha_registro: usuario.fecha_registro.map(|d| d.to_string()),
                id_refugio: usuario.id_refugio,
            },
            token,
        }),
    ))
}

/// GET /auth/me - Obtiene información del usuario autenticado
/// 
/// Requiere header: Authorization: Bearer <token>
#[utoipa::path(
    get,
    path = "/auth/me",
    responses(
        (status = 200, description = "User information", body = UserInfo),
        (status = 401, description = "Not authenticated - missing or invalid token")
    ),
    tag = "auth",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn me(
    Extension(user): Extension<AuthUser>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<UserInfo>, (StatusCode, String)> {
    // Buscar información completa del usuario
    let usuario = state
        .usuario_service
        .find_by_id(user.id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?;
    
    // Convertir rol
    let role = match usuario.rol.as_deref() {
        Some("admin") => UserRole::Admin,
        Some("refugio") => UserRole::Refugio,
        _ => UserRole::Normal,
    };
    
    Ok(Json(UserInfo {
        id_usuario: usuario.id_usuario,
        nombre: usuario.nombre,
        email: usuario.email,
        rol: role,
        telefono: usuario.telefono,
        direccion: usuario.direccion,
        fecha_registro: usuario.fecha_registro.map(|d| d.to_string()),
        id_refugio: usuario.id_refugio,
    }))
}
