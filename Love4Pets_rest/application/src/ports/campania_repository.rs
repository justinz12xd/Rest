use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::campania::{Campania, NewCampania, UpdateCampania};

#[async_trait]
pub trait CampaniaRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Campania>, AppError>;
    async fn get_by_id(&self, id: Uuid) -> Result<Option<Campania>, AppError>;
    async fn create(&self, native: NewCampania) -> Result<Campania, AppError>;
    async fn update(&self, id: Uuid, upd: UpdateCampania) -> Result<Campania, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
