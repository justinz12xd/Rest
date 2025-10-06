use std::sync::Arc;
use uuid::Uuid;
use crate::ports::animal_repository::AnimalRepository;
use crate::error::AppError;
use domain::models::animal::{Animal, NewAnimal, UpdateAnimal};

#[derive(Clone)]
pub struct AnimalService {
    repo: Arc<dyn AnimalRepository>,
}

impl AnimalService {
    pub fn new(repo: Arc<dyn AnimalRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Animal>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Animal>, AppError> {
        self.repo.get_by_id(id).await
    }

    pub async fn create(&self, new: NewAnimal) -> Result<Animal, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateAnimal) -> Result<Animal, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}
