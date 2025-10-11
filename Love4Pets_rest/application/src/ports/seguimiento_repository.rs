use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::seguimiento::{Seguimiento, NewSeguimiento, UpdateSeguimiento};

#[async_trait]
pub trait SeguimientoRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Seguimiento>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Seguimiento>, AppError>;
    async fn create(&self, new: NewSeguimiento) -> Result<Seguimiento, AppError>;
    async fn update(&self, id: Uuid, upd: UpdateSeguimiento) -> Result<Seguimiento, AppError>;
    async fn delete(&self, id: Uuid) -> Result<bool, AppError>;
}