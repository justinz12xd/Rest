use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateTipoCampaniaDto {
    pub id_tipo_campania: Uuid,
    pub nombre: String,
    pub descripcion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TipoCampaniaResponse {
    pub id_tipo_campania: Uuid,
    pub nombre: String,
    pub descripcion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateTipoCampaniaDto {
    pub nombre: Option<String>,
    pub descripcion: Option<String>,
}
