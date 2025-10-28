pub mod animal_dto;
pub mod especie_dto;
pub mod supervisor_dto;
pub mod campania_dto;
pub mod causa_urgente_dto;
pub mod usuario_dto;
pub mod tipo_campania_dto;
pub mod voluntario_dto;
pub mod publicacion_dto;
pub mod adopcion_dto;
pub mod refugio_dto;
pub mod seguimiento_dto;
pub mod donacion_dto;
pub mod pago_dto;
pub mod storage_dto;
pub mod auth_dto;

// Re-export auth_dto types
pub use auth_dto::{LoginRequest, RegisterRequest, AuthResponse, UserInfo, UserRole};