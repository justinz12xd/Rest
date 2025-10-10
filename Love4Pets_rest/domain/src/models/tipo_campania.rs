use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct TipoCampania {
    pub id_tipo_campania: Uuid,
    pub nombre: String,
    pub descripcion: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewTipoCampania {
    pub nombre: String,
    pub descripcion: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateTipoCampania {
    pub nombre: Option<String>,
    pub descripcion: Option<String>,
}

