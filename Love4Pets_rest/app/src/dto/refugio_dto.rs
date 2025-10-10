use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateRefugioDto {
    pub id_refugio: Uuid,
    pub nombre: String,
    pub direccion: String,
    pub telefono: String,
    pub descripcion: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct RefugioResponse {
    pub id_refugio: Uuid,
    pub nombre: String,
    pub direccion: String,
    pub telefono: String,
    pub descripcion: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateRefugioDto {
    pub nombre: Option<String>,
    pub direccion: Option<String>,
    pub telefono: String,
    pub descripcion: Option<String>,
}