use std::sync::Arc;
use uuid::Uuid;
use crate::ports::tipo_campania_repository::TipoCampaniaRepository;
use crate::error::AppError;
use domain::models::tipo_campania::{TipoCampania, NewTipoCampania, UpdateTipoCampania};

#[derive(Clone)]
pub struct TipoCampaniaService {
    repo: Arc<dyn TipoCampaniaRepository>,
}

impl TipoCampaniaService {
    pub fn new(repo: Arc<dyn TipoCampaniaRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<TipoCampania>, AppError> {
        self.repo.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<TipoCampania>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(&self, new: NewTipoCampania) -> Result<TipoCampania, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }   

    pub async fn update(&self, id: Uuid, upd: UpdateTipoCampania) -> Result<TipoCampania, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        self.repo.delete(id).await
    }
    
}