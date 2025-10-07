use std::sync::Arc;
use uuid::Uuid;
use crate::ports::causa_urgente_repository::CausaUrgenteRepository;
use crate::error::AppError;
use domain::models::causa_urgente::{CausaUrgente, NewCausaUrgente, UpdateCausaUrgente};

#[derive(Clone)]
pub struct CausaUrgenteService {
    repo: Arc<dyn CausaUrgenteRepository>,
}

impl CausaUrgenteService {
    pub fn new(repo: Arc<dyn CausaUrgenteRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<CausaUrgente>, AppError> {
        self.repo.list().await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<CausaUrgente, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewCausaUrgente) -> Result<CausaUrgente, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateCausaUrgente) -> Result<CausaUrgente, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}