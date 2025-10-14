use async_trait::async_trait;
use uuid::Uuid;
use crate::error::AppError;
use domain::models::pago::{Pago, NewPago, UpdatePago};

#[async_trait]
pub trait PagoRepository: Send + Sync {
    async fn create_pago(&self, new_pago: NewPago) -> Result<Pago, AppError>;
    async fn get_pago(&self, id: Uuid) -> Result<Pago, AppError>;
    async fn update_pago(&self, id: Uuid, update_pago: UpdatePago) -> Result<Pago, AppError>;
    async fn delete_pago(&self, id: Uuid) -> Result<(), AppError>;
}