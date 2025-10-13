use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateDonacionDto {
    pub monto: f64,
    pub fecha: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    #[serde(default)]
    pub metodo_pago: Option<String>, // "Stripe"
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DonacionResponse {
    pub id_donacion: Uuid,
    pub monto: f64,
    pub fecha: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub metodo_pago: String,
    pub estado_pago: String,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<String>,
    pub error_pago: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateDonacionDto {
    pub monto: Option<f64>,
    pub fecha: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
}