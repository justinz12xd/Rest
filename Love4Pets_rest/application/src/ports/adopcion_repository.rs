use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::adopcion::{Adopcion, NewAdopcion, UpdateAdopcion};

#[async_trait]
pub trait AdopcionRepository: Send + Sync {
    async fn create(&self, adopcion: NewAdopcion) -> Result<Adopcion, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Adopcion, AppError>;
    async fn list(&self) -> Result<Vec<Adopcion>, AppError>;
    async fn update(&self, id: Uuid, adopcion: UpdateAdopcion) -> Result<Adopcion, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}

