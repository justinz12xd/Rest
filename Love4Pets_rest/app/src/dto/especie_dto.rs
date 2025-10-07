use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct CreateEspecieDto {
    pub nombre: String,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateEspecieDto {
    pub nombre: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct EspecieResponse {
    pub id_especie: Uuid,
    pub nombre: String,
}