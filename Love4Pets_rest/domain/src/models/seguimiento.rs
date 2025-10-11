use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};


#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Seguimiento {
    pub id_seguimiento: Uuid,
    pub observaciones: Option<String>,
    pub fecha_seguimiento: Option<DateTime<Utc>>,
    pub id_animal: Uuid,
    pub id_supervisor: Uuid,
}


#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct NewSeguimiento {
    pub observaciones: Option<String>,
    pub fecha_seguimiento: Option<String>,
    pub id_animal: Uuid,
    pub id_supervisor: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateSeguimiento {
    pub observaciones: Option<String>,
    pub fecha_seguimiento: Option<String>,
    pub id_animal: Option<Uuid>,
    pub id_supervisor: Option<Uuid>,
}
    
