use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::publicacion::{Publicacion, NewPublicacion, UpdatePublicacion};

#[async_trait]
pub trait PublicacionRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Publicacion>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Publicacion>, AppError>;
    async fn create(&self, new: NewPublicacion) -> Result<Publicacion, AppError>;
    async fn update(&self, id: Uuid, upd: UpdatePublicacion) -> Result<Publicacion, AppError>;
    async fn delete(&self, id: Uuid) -> Result<bool, AppError>;
}
