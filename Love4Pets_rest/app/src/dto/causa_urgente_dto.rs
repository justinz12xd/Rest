use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct CreateCausaUrgenteDto {
    pub titulo: String,
    pub descripcion: Option<String>,
    pub meta: Option<f64>,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
    pub fotos: Option<Vec<String>>,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateCausaUrgenteDto {
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub meta: Option<f64>,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
    pub fotos: Option<Vec<String>>,
}

#[derive(Serialize, Clone, ToSchema)]
pub struct CausaUrgenteResponse {
    pub id_causa_urgente: Uuid,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub meta: Option<f64>,
    #[schema(value_type = Option<String>, example = "2024-12-31T23:59:59Z")]
    pub fecha_limite: Option<DateTime<Utc>>,
    pub id_refugio: Option<Uuid>,
    pub id_animal: Option<Uuid>,
    pub fotos: Option<Vec<String>>,
}
// Conversiones desde DTOs a modelos de dominio
impl From<CreateCausaUrgenteDto> for domain::models::causa_urgente::NewCausaUrgente {
    fn from(dto: CreateCausaUrgenteDto) -> Self {
        Self {
            titulo: dto.titulo,
            descripcion: dto.descripcion,
            meta: dto.meta,
            fecha_limite: dto.fecha_limite,
            id_refugio: dto.id_refugio,
            id_animal: dto.id_animal,
            fotos: dto.fotos,
        }
    }
}

impl From<UpdateCausaUrgenteDto> for domain::models::causa_urgente::UpdateCausaUrgente {
    fn from(dto: UpdateCausaUrgenteDto) -> Self {
        Self {
            titulo: dto.titulo,
            descripcion: dto.descripcion,
            meta: dto.meta,
            fecha_limite: dto.fecha_limite,
            id_refugio: dto.id_refugio,
            id_animal: dto.id_animal,
            fotos: dto.fotos,
        }
    }
}

// Conversiones desde modelos de dominio a DTOs de respuesta
impl From<domain::models::causa_urgente::CausaUrgente> for CausaUrgenteResponse {
    fn from(causa: domain::models::causa_urgente::CausaUrgente) -> Self {
        Self {
            id_causa_urgente: causa.id_causa_urgente,
            titulo: causa.titulo,
            descripcion: causa.descripcion,
            meta: causa.meta,
            fecha_limite: causa.fecha_limite,
            id_refugio: causa.id_refugio,
            id_animal: causa.id_animal,
            fotos: causa.fotos,
        }
    }
}
