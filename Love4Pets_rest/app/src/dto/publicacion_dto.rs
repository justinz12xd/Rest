use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct PublicacionResponse {
    pub id_publicacion: Uuid,
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_subida: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CreatePublicacionDto {
    pub id_publicacion: Uuid,
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_subida: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdatePublicacionDto {
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub fecha_subida: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}