use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::usuario::{Usuario, NewUsuario, UpdateUsuario};

#[async_trait]
pub trait UsuarioRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Usuario>, AppError>;
    async fn get_by_id(&self, id: Uuid) -> Result<Option<Usuario>, AppError>;
    async fn create(&self, native: NewUsuario) -> Result<Usuario, AppError>;
    async fn update(&self, id: Uuid, upd: UpdateUsuario) -> Result<Usuario, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}