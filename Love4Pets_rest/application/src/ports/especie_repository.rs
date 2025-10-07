// use async_trait::async_trait;
// use uuid::Uuid;
// use crate::error::AppError;
// use domain::models::especie::{Especie, NewAnimal, UpdateAnimal};

// #[async_trait]
// pub trait EspecieRepository: Send + Sync {
//     async fn list(&self) -> Result<Vec<Especie>, AppError>;
//     async fn get_by_id(&self, id: Uuid) -> Result<Especie>, AppError>;
//     async fn create(&selt, native: NewEspecie) -> Result<Especie>, AppError>;
//     async fn update(&self, id: Uuid, upd: UpdateAnimal) -> Result<Especie>, AppError>;
//     async fn delete(&self, id: Uuid) -> Result<(), AppError>;
// }