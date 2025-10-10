use std::sync::Arc;
use uuid::Uuid;
use crate::ports::refugio_repository::RefugioRepository;
use crate::error::AppError;
use domain::models::refugio::{Refugio, NewRefugio, UpdateRefugio};

#[derive(Clone)]
pub struct RefugioService {
    repository: Arc<dyn RefugioRepository>,
}

impl RefugioService {
    pub fn new(repository: Arc<dyn RefugioRepository>) -> Self {
        RefugioService { repository }
    }

    pub async fn create(&self, new_refugio: NewRefugio) -> Result<Refugio, AppError> {
        self.repository.create(new_refugio).await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Refugio, AppError> {
        self.repository.find_by_id(id).await
    }

    pub async fn list(&self) -> Result<Vec<Refugio>, AppError> {
        self.repository.list().await
    }

    pub async fn update(&self, id: Uuid, update_refugio: UpdateRefugio) -> Result<Refugio, AppError> {
        self.repository.update(id, update_refugio).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repository.delete(id).await
    }
}