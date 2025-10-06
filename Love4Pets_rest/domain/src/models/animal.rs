// domain/src/models/animal.rs
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;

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

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewAnimal {
    pub nombre: String,
    pub id_especie: Option<Uuid>,
    pub edad: Option<i32>,
    pub estado: Option<String>,
    pub descripcion: Option<String>,
    pub fotos: Option<Vec<String>>,
    pub estado_adopcion: Option<String>,
    pub id_refugio: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateAnimal {
    pub nombre: Option<String>,
    pub id_especie: Option<Uuid>,
    pub edad: Option<i32>,
    pub estado: Option<String>,
    pub descripcion: Option<String>,
    pub fotos: Option<Vec<String>>,
    pub estado_adopcion: Option<String>,
    pub id_refugio: Option<Uuid>,
}
