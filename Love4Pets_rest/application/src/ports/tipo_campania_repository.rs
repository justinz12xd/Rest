use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::tipo_campania::{TipoCampania, NewTipoCampania, UpdateTipoCampania};

#[async_trait]
pub trait TipoCampaniaRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<TipoCampania>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<TipoCampania>, AppError>;
    async fn create(&self, new: NewTipoCampania) -> Result<TipoCampania, AppError>;
    async fn update(&self, id: Uuid, upd: UpdateTipoCampania) -> Result<TipoCampania, AppError>;
    async fn delete(&self, id: Uuid) -> Result<bool, AppError>;
}