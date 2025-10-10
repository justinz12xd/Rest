use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateVoluntarioDto {
    pub id_voluntario: Uuid,
    pub rol: String,
    pub estado: String,
    pub id_usuario: Uuid,
    pub id_campania: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NewVoluntarioDto {
    pub rol: String,
    pub estado: String,
    pub id_usuario: Uuid,
    pub id_campania: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VoluntarioResponse {
    pub id_voluntario: Uuid,
    pub rol: String,
    pub estado: String,
    pub id_usuario: Uuid,
    pub id_campania: Uuid,
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateVoluntarioDto {
    pub rol: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_campania: Option<Uuid>,

}