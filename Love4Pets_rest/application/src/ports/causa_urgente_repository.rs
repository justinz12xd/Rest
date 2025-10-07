use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::causa_urgente::{CausaUrgente, NewCausaUrgente, UpdateCausaUrgente};

#[async_trait]
pub trait CausaUrgenteRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<CausaUrgente>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<CausaUrgente, AppError>;
    async fn create(&self, new_causa_urgente: NewCausaUrgente) -> Result<CausaUrgente, AppError>;
    async fn update(&self, id: Uuid, update: UpdateCausaUrgente) -> Result<CausaUrgente, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}