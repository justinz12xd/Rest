use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Animal model for API documentation
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Animal {
    pub id_animal: Uuid,
    pub nombre: String,
    pub id_especie: Option<Uuid>,
    pub especie: Option<String>,
    pub edad: Option<i32>,
    pub estado: Option<String>,
    pub descripcion: Option<String>,
    pub fotos: Option<Vec<String>>,
    pub estado_adopcion: Option<String>,
    pub id_refugio: Option<Uuid>,
}
