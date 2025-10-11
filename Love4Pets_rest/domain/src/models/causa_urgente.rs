use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CausaUrgente {
    pub id_causa_urgente: Uuid,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub meta: Option<f64>,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
    pub fotos: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CausaUrgenteResponse {
    pub id_causa_urgente: Uuid,
    pub titulo: String,
    pub descripcion: String,
    pub meta: f64,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Uuid,
    pub id_animal: Uuid,
    pub fotos: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewCausaUrgente {
    pub titulo: String,
    pub descripcion: Option<String>,
    pub meta: Option<f64>,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
    pub fotos: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateCausaUrgente {
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub meta: Option<f64>,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
    pub fotos: Option<Vec<String>>,
}