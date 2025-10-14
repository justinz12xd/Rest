use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Pago {
    pub id_pago: Uuid,
    pub monto: f64,
    pub metodo_pago: String,
    pub estado_pago: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<DateTime<Utc>>,
    pub error_pago: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub id_donacion: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewPago {
    pub monto: f64,
    pub metodo_pago: String,
    pub estado_pago: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<DateTime<Utc>>,
    pub error_pago: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub id_donacion: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdatePago {
    pub monto: Option<f64>,
    pub metodo_pago: Option<String>,
    pub estado_pago: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<DateTime<Utc>>,
    pub error_pago: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub id_donacion: Option<Uuid>,
}