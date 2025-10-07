use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Campania {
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

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewCampania {
    pub id_tipo_campania: Option<Uuid>,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub fecha_inicio: Option<DateTime<Utc>>,
    pub fecha_fin: Option<DateTime<Utc>>,
    pub lugar: Option<String>,
    pub organizador: Option<String>,
    pub estado: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateCampania {
    pub id_tipo_campania: Option<Uuid>,
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_inicio: Option<DateTime<Utc>>,
    pub fecha_fin: Option<DateTime<Utc>>,
    pub lugar: Option<String>,
    pub organizador: Option<String>,
    pub estado: Option<String>,
}