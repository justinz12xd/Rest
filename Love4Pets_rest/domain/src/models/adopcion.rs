use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Adopcion {
    pub id_adopcion: Uuid,
    pub fecha_adopcion: Option<DateTime<Utc>>,
    pub estado: Option<String>,
    pub id_publicacion: Option<Uuid>,
    pub id_usuario: Option<Uuid>,
    pub nombre_solicitante: Option<String>,
    pub email_solicitante: Option<String>,
    pub telefono_solicitante: Option<String>,
    pub direccion_solicitante: Option<String>,
    pub mensaje: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewAdopcion {
    pub fecha_adopcion: Option<DateTime<Utc>>,
    pub estado: Option<String>,
    pub id_publicacion: Option<Uuid>,
    pub id_usuario: Option<Uuid>,
    pub nombre_solicitante: Option<String>,
    pub email_solicitante: Option<String>,
    pub telefono_solicitante: Option<String>,
    pub direccion_solicitante: Option<String>,
    pub mensaje: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateAdopcion {
    pub fecha_adopcion: Option<DateTime<Utc>>,
    pub estado: Option<String>,
    pub id_publicacion: Option<Uuid>,
    pub id_usuario: Option<Uuid>,
    pub nombre_solicitante: Option<String>,
    pub email_solicitante: Option<String>,
    pub telefono_solicitante: Option<String>,
    pub direccion_solicitante: Option<String>,
    pub mensaje: Option<String>,
}