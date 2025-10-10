use std::sync::Arc;
use uuid::Uuid;
use crate::ports::voluntario_repository::VoluntarioRepository;
use crate::error::AppError;
use domain::models::voluntario::{Voluntario, NewVoluntario, UpdateVoluntario};

#[derive(Clone)]
pub struct VoluntarioService {
    repo: Arc<dyn VoluntarioRepository>,
}

impl VoluntarioService {
    pub fn new(repo: Arc<dyn VoluntarioRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Voluntario>, AppError> {
        self.repo.list().await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Voluntario, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewVoluntario) -> Result<Voluntario, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateVoluntario) -> Result<Voluntario, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
    
}