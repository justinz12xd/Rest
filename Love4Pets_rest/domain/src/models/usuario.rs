// domain/src/models/animal.rs
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Usuario {
    pub id_usuario: Uuid,
    pub nombre: String,
    pub email: String,
    pub contrasenia: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewUsuario {
    pub nombre: String,
    pub email: String,
    pub contrasenia: String,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateUsuario {
    pub nombre: Option<String>,
    pub email: Option<String>,
    pub contrasenia: Option<String>,
    pub telefono: Option<String>,
    pub direccion: Option<String>,
    pub fecha_registro: Option<String>,
}