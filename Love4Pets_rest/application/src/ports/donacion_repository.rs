use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::donacion::{Donacion, NewDonacion, UpdateDonacion};

#[async_trait]
pub trait DonacionRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Donacion>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Donacion>, AppError>;
    async fn create(&self, new: NewDonacion) -> Result<Donacion, AppError>;
    async fn update(&self, id: Uuid, upd: UpdateDonacion) -> Result<Donacion, AppError>;
    async fn delete(&self, id: Uuid) -> Result<bool, AppError>;
}

