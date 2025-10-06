use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::animal::{Animal, NewAnimal, UpdateAnimal};

#[async_trait]
pub trait AnimalRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Animal>, AppError>;
    async fn get_by_id(&self, id: Uuid) -> Result<Option<Animal>, AppError>;
    async fn create(&self, native: NewAnimal) -> Result<Animal, AppError>;
    async fn update(&self, id: Uuid, upd: UpdateAnimal) -> Result<Animal, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}