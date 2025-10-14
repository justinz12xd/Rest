use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

// DTO para iniciar un pago con Stripe
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct InitPaymentRequest {
    /// Monto en la moneda especificada (ej: 50.00 para $50)
    pub amount: f64,
    /// Código de moneda ISO (ej: "usd", "eur", "mxn")
    #[serde(default = "default_currency")]
    pub currency: String,
    /// Descripción opcional del pago
    pub description: Option<String>,
    /// ID de la donación asociada (opcional)
    pub id_donacion: Option<Uuid>,
}

fn default_currency() -> String {
    "usd".to_string()
}

// Respuesta al iniciar un pago
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct InitPaymentResponse {
    /// Client Secret de Stripe para completar el pago en el frontend
    pub client_secret: String,
    /// ID del PaymentIntent en Stripe
    pub payment_intent_id: String,
    /// ID del pago en nuestra base de datos
    pub id_pago: Uuid,
}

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