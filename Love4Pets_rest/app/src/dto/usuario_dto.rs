use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateUsuarioDto {
    pub id_usuario : Uuid,
    pub nombre: String,
    pub email: String,
    pub contrasenia: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NewUsuarioDto {
    pub nombre: String,
    pub email: String,
    pub contrasenia: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UsuarioResponse {
    pub id_usuario: Uuid,
    pub nombre: String,
    pub email: String,
    pub contrasenia: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateUsuarioDto {
    pub nombre: Option<String>,
    pub email: Option<String>,
    pub contrasenia: Option<String>,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<String>,
}
