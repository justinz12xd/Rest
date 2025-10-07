use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct CreateAnimalDto {
    pub nombre: String,
    pub id_especie: Option<Uuid>,
    pub edad: Option<i32>,
    pub estado: Option<String>,
    pub descripcion: Option<String>,
    pub fotos: Option<Vec<String>>,
    pub estado_adopcion: Option<String>,
    pub id_refugio: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateAnimalDto {
    pub nombre: Option<String>,
    pub id_especie: Option<Uuid>,
    pub edad: Option<i32>,
    pub estado: Option<String>,
    pub descripcion: Option<String>,
    pub fotos: Option<Vec<String>>,
    pub estado_adopcion: Option<String>,
    pub id_refugio: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
pub struct AnimalResponse {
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
