use std::sync::Arc;
use uuid::Uuid;
use crate::ports::donacion_repository::DonacionRepository;
use crate::error::AppError;
use domain::models::donacion::{Donacion, NewDonacion, UpdateDonacion};

#[derive(Clone)]
pub struct DonacionService {
    repo: Arc<dyn DonacionRepository>,
}

impl DonacionService {
    pub fn new(repo: Arc<dyn DonacionRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Donacion>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Donacion>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewDonacion) -> Result<Donacion, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }   

    pub async fn update(&self, id: Uuid, upd: UpdateDonacion) -> Result<Donacion, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        self.repo.delete(id).await
    }
    
}
