use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateEspecieDto {
    pub nombre: String,
}

#[derive(Deserialize)]
pub struct UpdateEspecieDto {
    pub nombre: Option<String>,
}

#[derive(Serialize)]
pub struct EspecieResponse {
    pub id_especie: Uuid,
    pub nombre: String,
}