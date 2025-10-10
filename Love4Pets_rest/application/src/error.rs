use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("db error: {0}")]
    DbError(String),
    #[error("validation error: {0}")]
    Validation(String),
    #[error("internal: {0}")]
    Internal(String),
    
}
