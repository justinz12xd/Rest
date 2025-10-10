use std::sync::Arc;
use uuid::Uuid;
use crate::ports::adopcion_repository::AdopcionRepository;
use crate::error::AppError;
use domain::models::adopcion::{Adopcion, NewAdopcion, UpdateAdopcion};

#[derive(Clone)]
pub struct AdopcionService {
    repo: Arc<dyn AdopcionRepository>,
}

impl AdopcionService {
    pub fn new(repo: Arc<dyn AdopcionRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Adopcion>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Adopcion, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewAdopcion) -> Result<Adopcion, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateAdopcion) -> Result<Adopcion, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}