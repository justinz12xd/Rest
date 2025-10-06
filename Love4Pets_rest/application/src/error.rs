use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("db error: {0}")]
    DbError(String),
    #[error("validation error: {0}")]
    Validation(String),
    #[error("internal: {0}")]
    Internal(String),
}
