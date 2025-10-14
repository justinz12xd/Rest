use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Donacion {
    pub id_donacion: Uuid,
    pub monto: f64,
    pub fecha: Option<DateTime<Utc>>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub estado_donacion: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewDonacion {
    pub monto: f64,
    pub fecha: Option<DateTime<Utc>>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateDonacion {
    pub monto: Option<f64>,
    pub fecha: Option<DateTime<Utc>>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub estado_donacion: Option<String>,
}