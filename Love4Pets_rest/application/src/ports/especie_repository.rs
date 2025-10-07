use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::especie::{Especie, NewEspecie, UpdateEspecie};

#[async_trait]
pub trait EspecieRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Especie>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Especie, AppError>;
    async fn create(&self, new_especie: NewEspecie) -> Result<Especie, AppError>;
    async fn update(&self, id: Uuid, update: UpdateEspecie) -> Result<Especie, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}