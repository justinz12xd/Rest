use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};

#[derive(Deserialize, ToSchema)]
pub struct CreateCampaniaDto {
    pub id_tipo_campania: Option<Uuid>,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub fecha_inicio: Option<DateTime<Utc>>,
    pub fecha_fin: Option<DateTime<Utc>>,
    pub lugar: Option<String>,
    pub organizador: Option<String>,
    pub estado: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateCampaniaDto {
    pub id_tipo_campania: Option<Uuid>,
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_inicio: Option<DateTime<Utc>>,
    pub fecha_fin: Option<DateTime<Utc>>,
    pub lugar: Option<String>,
    pub organizador: Option<String>,
    pub estado: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct CampaniaResponse {
    pub id_campania: Uuid,
    pub id_tipo_campania: Option<Uuid>,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub fecha_inicio: Option<DateTime<Utc>>,
    pub fecha_fin: Option<DateTime<Utc>>,
    pub lugar: Option<String>,
    pub organizador: Option<String>,
    pub estado: Option<String>,
}