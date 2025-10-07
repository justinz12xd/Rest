use serde::{Serialize, Deserialize};
use uuid::Uuid;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Supervisor {
    pub id_supervisor: Uuid, 
    pub nombre: String,
    pub total_animales: Option<i32>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewSupervisor {
    pub nombre: String,
    pub total_animales: Option<i32>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateSupervisor {
    pub nombre: Option<String>,
    pub total_animales: Option<i32>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
}