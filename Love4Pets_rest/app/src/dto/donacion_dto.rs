use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateDonacionDto {
    pub monto: f64,
    pub fecha: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DonacionResponse {
    pub id_donacion: Uuid,
    pub monto: f64,
    pub fecha: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub estado_donacion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateDonacionDto {
    pub monto: Option<f64>,
    pub fecha: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub estado_donacion: Option<String>,
}