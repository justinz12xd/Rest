use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;

/// Métodos de pago soportados
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub enum MetodoPago {
    Stripe,
}

impl Default for MetodoPago {
    fn default() -> Self {
        MetodoPago::Stripe
    }
}

/// Estados de pago
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub enum EstadoPago {
    Pendiente,
    Procesando,
    Completado,
    Fallido,
    Reembolsado,
}

impl Default for EstadoPago {
    fn default() -> Self {
        EstadoPago::Pendiente
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Donacion {
    pub id_donacion: Uuid,
    pub monto: f64,
    pub fecha: Option<DateTime<Utc>>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    
    // Campos de pago con Stripe
    pub metodo_pago: MetodoPago,
    pub estado_pago: EstadoPago,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<DateTime<Utc>>,
    pub error_pago: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewDonacion {
    pub monto: f64,
    pub fecha: Option<DateTime<Utc>>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub metodo_pago: Option<MetodoPago>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateDonacion {
    pub monto: Option<f64>,
    pub fecha: Option<DateTime<Utc>>,
    pub id_usuario: Option<Uuid>,
    pub id_causa_urgente: Option<Uuid>,
    pub estado_pago: Option<EstadoPago>,
    pub stripe_payment_intent_id: Option<String>,
    pub stripe_charge_id: Option<String>,
    pub fecha_pago_completado: Option<DateTime<Utc>>,
    pub error_pago: Option<String>,
}