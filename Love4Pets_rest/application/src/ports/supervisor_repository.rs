use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::supervisor::{Supervisor, NewSupervisor, UpdateSupervisor};

#[async_trait]
pub trait SupervisorRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Supervisor>, AppError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Supervisor, AppError>;
    async fn create(&self, new_supervisor: NewSupervisor) -> Result<Supervisor, AppError>;
    async fn update(&self, id: Uuid, update: UpdateSupervisor) -> Result<Supervisor, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}