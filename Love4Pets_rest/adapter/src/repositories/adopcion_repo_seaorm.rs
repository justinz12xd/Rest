use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{adopcion as adopcion_entity};
use domain::models::adopcion::{Adopcion, NewAdopcion, UpdateAdopcion};
use application::ports::adopcion_repository::AdopcionRepository;
use application::AppError;
use chrono::Utc;


pub struct SeaOrmAdopcionRepository {
    db: DatabaseConnection,
}

impl SeaOrmAdopcionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        SeaOrmAdopcionRepository { db }
    }
    fn from_model(m: adopcion_entity::Model) -> Adopcion {
        // Convert DB model -> domain model
        Adopcion {
            id_adopcion: m.id_adopcion,
            fecha_adopcion: m.fecha_adopcion.map(|dt| dt.with_timezone(&Utc)),
            estado: m.estado,
            id_publicacion: m.id_publicacion,
            id_usuario: m.id_usuario,
            nombre_solicitante: m.nombre_solicitante,
            email_solicitante: m.email_solicitante,
            telefono_solicitante: m.telefono_solicitante,
            direccion_solicitante: m.direccion_solicitante,
            mensaje: m.mensaje,
        }
    }
}

#[async_trait]
impl AdopcionRepository for SeaOrmAdopcionRepository {
    async fn list(&self) -> Result<Vec<Adopcion>, AppError> {
        let res = adopcion_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Adopcion, AppError> {
        let m = adopcion_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Adopcion not found".to_string()))?;
        Ok(Self::from_model(m))
    }

    async fn create(&self, new_adopcion: NewAdopcion) -> Result<Adopcion, AppError> {
        let adopcion_active = adopcion_entity::ActiveModel {
            id_adopcion: Set(Uuid::new_v4()),
            fecha_adopcion: Set(new_adopcion.fecha_adopcion.map(|dt| dt.fixed_offset())),
            estado: Set(new_adopcion.estado),
            id_publicacion: Set(new_adopcion.id_publicacion),
            id_usuario: Set(new_adopcion.id_usuario),
            nombre_solicitante: Set(new_adopcion.nombre_solicitante),
            email_solicitante: Set(new_adopcion.email_solicitante),
            telefono_solicitante: Set(new_adopcion.telefono_solicitante),
            direccion_solicitante: Set(new_adopcion.direccion_solicitante),
            mensaje: Set(new_adopcion.mensaje),
        };

        let res = adopcion_active
            .insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, update_adopcion: UpdateAdopcion) -> Result<Adopcion, AppError> {
        let adopcion = adopcion_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Adopcion not found".to_string()))?;

        let mut adopcion_active: adopcion_entity::ActiveModel = adopcion.into_active_model();

        if let Some(fecha_adopcion) = update_adopcion.fecha_adopcion {
            adopcion_active.fecha_adopcion = Set(Some(fecha_adopcion.fixed_offset()));
        }
        if let Some(estado) = update_adopcion.estado {
            adopcion_active.estado = Set(Some(estado));
        }
        if let Some(id_publicacion) = update_adopcion.id_publicacion {
            adopcion_active.id_publicacion = Set(Some(id_publicacion));
        }
        if let Some(id_usuario) = update_adopcion.id_usuario {
            adopcion_active.id_usuario = Set(Some(id_usuario));
        }

        let res = adopcion_active
            .update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(res))
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let adopcion = adopcion_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Adopcion not found".to_string()))?;

        let active_model: adopcion_entity::ActiveModel = adopcion.into_active_model();
        active_model
            .delete(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(())
    }
}