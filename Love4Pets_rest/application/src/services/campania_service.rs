use std::sync::Arc;
use uuid::Uuid;
use crate::ports::campania_repository::CampaniaRepository;
use crate::error::AppError;
use domain::models::campania::{Campania, NewCampania, UpdateCampania};

#[derive(Clone)]
pub struct CampaniaService {
    repo: Arc<dyn CampaniaRepository>,
}

impl CampaniaService {
    pub fn new(repo: Arc<dyn CampaniaRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Campania>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Campania>, AppError> {
        self.repo.get_by_id(id).await
    }

    pub async fn create(&self, new: NewCampania) -> Result<Campania, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateCampania) -> Result<Campania, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
    
}