use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct CreateSupervisorDto {
    pub nombre: String,
    pub total_animales: Option<i32>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateSupervisorDto {
    pub nombre: Option<String>,
    pub total_animales: Option<i32>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
pub struct SupervisorResponse {
    pub id_supervisor: Uuid,
    pub nombre: String,
    pub total_animales: Option<i32>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}