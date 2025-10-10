use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Refugio {
    pub id_refugio: Uuid,
    pub nombre: String,
    pub direccion: String,
    pub telefono: String,
    pub descripcion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NewRefugio {
    pub nombre: String,
    pub direccion: String,
    pub telefono: String,
    pub descripcion: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateRefugio {
    pub nombre: Option<String>,
    pub direccion: Option<String>,
    pub telefono: Option<String>,
    pub descripcion: Option<String>,
}
