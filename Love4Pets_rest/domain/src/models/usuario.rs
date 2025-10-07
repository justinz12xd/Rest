// domain/src/models/animal.rs
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Usuario {
    id_usuario: Uuid,
    nombre: String,
    email: String,
    contrasenia: String,
    telefono: Option<String>,
    direccion: Option<String>,
    fecha_registro: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewUsuario {
    nombre: String,
    email: String,
    contrasenia: String,
    telefono: Option<String>,
    direccion: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateUsuario {
    nombre: Option<String>,
    email: Option<String>,
    contrasenia: Option<String>,
    telefono: Option<String>,
    direccion: Option<String>,
    fecha_registro: Option<String>,
}