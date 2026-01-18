use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct CreateAdopcionDto {
    pub fecha_adopcion: Option<String>,
    pub estado: Option<String>,
    /// ID del usuario (opcional para adopciones públicas sin cuenta)
    pub id_usuario: Option<Uuid>,
    /// ID de la publicación (opcional, se puede crear adopción directa)
    pub id_publicacion: Option<Uuid>,
    /// ID del animal (alternativo a id_publicacion para adopciones directas)
    pub id_animal: Option<Uuid>,
    pub nombre_solicitante: Option<String>,
    pub email_solicitante: Option<String>,
    pub telefono_solicitante: Option<String>,
    pub direccion_solicitante: Option<String>,
    pub mensaje: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateAdopcionDto {
    pub fecha_adopcion: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_publicacion: Option<Uuid>,
    pub nombre_solicitante: Option<String>,
    pub email_solicitante: Option<String>,
    pub telefono_solicitante: Option<String>,
    pub direccion_solicitante: Option<String>,
    pub mensaje: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct AdopcionResponse {
    pub id_adopcion: Uuid,
    pub fecha_adopcion: Option<String>,
    pub estado: Option<String>,
    pub id_usuario: Option<Uuid>,
    pub id_publicacion: Option<Uuid>,
    pub nombre_solicitante: Option<String>,
    pub email_solicitante: Option<String>,
    pub telefono_solicitante: Option<String>,
    pub direccion_solicitante: Option<String>,
    pub mensaje: Option<String>,
}