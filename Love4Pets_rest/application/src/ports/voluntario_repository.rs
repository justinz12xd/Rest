use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::voluntario::{Voluntario, NewVoluntario, UpdateVoluntario};

#[async_trait]
pub trait VoluntarioRepository: Send + Sync {
    async fn create(&self, voluntario: NewVoluntario) -> Result<Voluntario, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Voluntario, AppError>;
    async fn list(&self) -> Result<Vec<Voluntario>, AppError>;
    async fn update(&self, id: Uuid, voluntario: UpdateVoluntario) -> Result<Voluntario, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}