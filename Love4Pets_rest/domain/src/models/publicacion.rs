use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Publicacion {
    pub id_publicacion: Uuid,
    pub titulo: String,
    pub descripcion: String,
    pub fecha_subida: Option<DateTime<Utc>>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewPublicacion {
    pub titulo: String,
    pub descripcion: String,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdatePublicacion {
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_subida: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}