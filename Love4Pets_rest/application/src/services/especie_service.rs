// use std::sync::Arc;
// use uuid::Uuid;
// use crate::ports::especie_repository::EspecieRepository;
// use crate::error::AppError;
// use domain::models::especie::{Especie, NewEspecie, UpdateEspecie};


// #[derive(Clone)]
// pub struct EspecieService {
//     repo: Arc<dyn EspecieRepository>,
// }

// impl EspecieService {
//     pub fn new(repo: Arc<dyn EspecieRepository>) -> Self {
//         Self { repo }
//     }

//     pub async fn list(&self) -> Result<Vec<Especie>, AppError> {
//         self.repo.list().await
//     }

//     pub async fn get(&self, id: Uuid) -> Result<Option<Especie>, AppError> {
//         self.repo.get_by_id(id).await
//     }

//     pub async fn create(&self, new: NewEspecie) -> Result<Especie, AppError> {
//         // aquí iría validación de negocio
//         self.repo.create(new).await
//     }

//     pub async fn update(&self, id: Uuid, upd: UpdateEspecie) -> Result<Especie, AppError> {
//         self.repo.update(id, upd).await
//     }

//     pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
//         self.repo.delete(id).await
//     }
// }