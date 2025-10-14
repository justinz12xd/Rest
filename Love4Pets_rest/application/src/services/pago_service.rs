use std::sync::Arc;
use uuid::Uuid;
use crate::ports::pago_repository::PagoRepository;
use crate::error::AppError;
use domain::models::pago::{Pago, NewPago, UpdatePago};

#[derive(Clone)]
pub struct PagoService {
    repo: Arc<dyn PagoRepository>,
}

impl PagoService {
    pub fn new(repo: Arc<dyn PagoRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_pago(&self, id: Uuid) -> Result<Pago, AppError> {
        self.repo.get_pago(id).await
    }

    pub async fn create_pago(&self, new: NewPago) -> Result<Pago, AppError> {
        // aquí iría validación de negocio
        self.repo.create_pago(new).await
    }   

    pub async fn update_pago(&self, id: Uuid, upd: UpdatePago) -> Result<Pago, AppError> {
        self.repo.update_pago(id, upd).await
    }

    pub async fn delete_pago(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete_pago(id).await
    }
}