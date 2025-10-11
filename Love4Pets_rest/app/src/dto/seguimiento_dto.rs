use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateSeguimientoDto {
    pub id_seguimiento: Uuid,
    pub observaciones: Option<String>,
    pub fecha_seguimiento: Option<String>,
    pub id_animal: Uuid,
    pub id_supervisor: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct SeguimientoResponse {
    pub id_seguimiento: Uuid,
    pub observaciones: Option<String>,
    pub fecha_seguimiento: Option<String>,
    pub id_animal: Uuid,
    pub id_supervisor: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateSeguimientoDto {
    pub observaciones: Option<String>,
    pub fecha_seguimiento: Option<String>,
    pub id_animal: Option<Uuid>,
    pub id_supervisor: Option<Uuid>,
}