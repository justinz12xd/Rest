use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Voluntario {
    pub id_voluntario: Uuid,
    pub rol: String,
    pub estado: String,
    pub id_usuario: Uuid,
    pub id_campania: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct VoluntarioResponse  {
    pub id_voluntario: Uuid,
    pub rol: String,
    pub estado: String,
    pub id_usuario: Uuid,
    pub id_campania: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewVoluntario {
    pub rol: String,
    pub estado: String,
    pub id_usuario: Uuid,
    pub id_campania: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateVoluntario {
    pub rol: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_campania: Option<Uuid>,
}