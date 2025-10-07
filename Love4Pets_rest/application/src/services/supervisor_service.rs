use std::sync::Arc;
use uuid::Uuid;
use crate::ports::supervisor_repository::SupervisorRepository;
use crate::error::AppError;
use domain::models::supervisor::{Supervisor, NewSupervisor, UpdateSupervisor};

#[derive(Clone)]
pub struct SupervisorService {
    repo: Arc<dyn SupervisorRepository>,
}

impl SupervisorService {
    pub fn new(repo: Arc<dyn SupervisorRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Supervisor>, AppError> {
        self.repo.list().await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Supervisor, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewSupervisor) -> Result<Supervisor, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateSupervisor) -> Result<Supervisor, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}