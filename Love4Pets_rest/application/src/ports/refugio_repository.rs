use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::refugio::{Refugio, NewRefugio, UpdateRefugio};

#[async_trait]
pub trait RefugioRepository: Send + Sync {
    async fn create(&self, refugio: NewRefugio) -> Result<Refugio, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Refugio, AppError>;
    async fn list(&self) -> Result<Vec<Refugio>, AppError>;
    async fn update(&self, id: Uuid, refugio: UpdateRefugio) -> Result<Refugio, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}

