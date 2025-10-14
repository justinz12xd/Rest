use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct PagoResponse {
    pub id_pago: Uuid,
    pub monto: f64,
    pub metodo_pago: String,
    pub estado_pago: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<String>,
    pub error_pago: Option<String>,
    pub created_at: Option<String>,
    pub id_donacion: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CreatePagoDto {
    pub monto: f64,
    pub metodo_pago: String,
    pub estado_pago: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<String>,
    pub error_pago: Option<String>,
    pub created_at: Option<String>,
    pub id_donacion: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdatePagoDto {
    pub monto: Option<f64>,
    pub metodo_pago: Option<String>,
    pub estado_pago: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<String>,
    pub error_pago: Option<String>,
    pub created_at: Option<String>,
    pub id_donacion: Option<Uuid>,
}