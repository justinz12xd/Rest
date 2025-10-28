use std::sync::Arc;
use uuid::Uuid;
use crate::ports::usuario_repository::UsuarioRepository;
use crate::error::AppError;
use domain::models::usuario::{Usuario, NewUsuario, UpdateUsuario};

#[derive(Clone)]
pub struct UsuarioService {
    repo: Arc<dyn UsuarioRepository>,
}

impl UsuarioService {
    pub fn new(repo: Arc<dyn UsuarioRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Usuario>, AppError> {
        self.repo.list().await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Usuario, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Usuario, AppError> {
        self.repo.find_by_email(email).await
    }

    pub async fn create(&self, new: NewUsuario) -> Result<Usuario, AppError> {
        // aquí iría validación de negocio
        self.repo.create(new).await
    }

    pub async fn update(&self, id: Uuid, upd: UpdateUsuario) -> Result<Usuario, AppError> {
        self.repo.update(id, upd).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
    
}