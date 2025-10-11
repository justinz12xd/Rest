use std::sync::Arc;
use uuid::Uuid;
use crate::ports::seguimientoio_repository::SeguimientoRepository;
use crate::error::AppError;
use domain::models::seguimiento::{Seguimiento, NewSeguimiento, UpdateSeguimiento};

#[derive(Clone)]
pub struct SeguimientoService {
    repo: Arc<dyn SeguimientoRepository>,
}

impl SeguimientoService {
    pub fn new(repo: Arc<dyn SeguimientoRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Seguimiento>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Seguimiento>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewSeguimiento) -> Result<Seguimiento, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }   

    pub async fn update(&self, id: Uuid, upd: UpdateSeguimiento) -> Result<Seguimiento, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        self.repo.delete(id).await
    }
    
}