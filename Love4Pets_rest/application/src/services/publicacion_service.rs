use std::sync::Arc;
use uuid::Uuid;
use crate::ports::publicacion_repository::PublicacionRepository;
use crate::error::AppError;
use domain::models::publicacion::{Publicacion, NewPublicacion, UpdatePublicacion};

#[derive(Clone)]
pub struct PublicacionService {
    repo: Arc<dyn PublicacionRepository>,
}

impl PublicacionService {
    pub fn new(repo: Arc<dyn PublicacionRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Publicacion>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Publicacion>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewPublicacion) -> Result<Publicacion, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }   

    pub async fn update(&self, id: Uuid, upd: UpdatePublicacion) -> Result<Publicacion, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        self.repo.delete(id).await
    }
}
