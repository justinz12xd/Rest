use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{seguimiento as seguimiento_entity};
use domain::models::seguimiento::{Seguimiento, NewSeguimiento, UpdateSeguimiento};
use application::ports::seguimiento_repository::SeguimientoRepository;
use application::AppError;
use chrono::Utc;

pub struct SeaOrmSeguimientoRepository {
    db: DatabaseConnection,
}

impl SeaOrmSeguimientoRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: seguimiento_entity::Model) -> Seguimiento {
        // Convert DB model -> domain model
        Seguimiento {
            id_seguimiento: m.id_seguimiento,
            observaciones: m.observaciones,
            fecha_seguimiento: m.fecha_seguimiento.map(|dt| dt.naive_utc().and_utc()),
            id_animal: m.id_animal.unwrap_or_default(),
            id_supervisor: m.id_supervisor.unwrap_or_default(),
        }
    }
}

#[async_trait]
impl SeguimientoRepository for SeaOrmSeguimientoRepository {
    async fn list(&self) -> Result<Vec<Seguimiento>, AppError> {
        let res = seguimiento_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Seguimiento>, AppError> {
        let m = seguimiento_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(m.map(Self::from_model))
    }

    async fn create(&self, new: NewSeguimiento) -> Result<Seguimiento, AppError> {
        let active_model = seguimiento_entity::ActiveModel {
            id_seguimiento: Set(Uuid::new_v4()),
            titulo: Set(String::new()), // Valor por defecto para titulo
            observaciones: Set(new.observaciones),
            fecha_seguimiento: Set(Some(Utc::now().into())),
            id_animal: Set(Some(new.id_animal)),
            id_supervisor: Set(Some(new.id_supervisor)),
        };
        let res = active_model.insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, upd: UpdateSeguimiento) -> Result<Seguimiento, AppError> {
        let model = seguimiento_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound("Seguimiento".into()))?;
        
        let mut active_model: seguimiento_entity::ActiveModel = model.into_active_model();
        
        if upd.observaciones.is_some() {
            active_model.observaciones = Set(upd.observaciones);
        }
        if upd.id_animal.is_some() {
            active_model.id_animal = Set(upd.id_animal);
        }
        if upd.id_supervisor.is_some() {
            active_model.id_supervisor = Set(upd.id_supervisor);
        }
        
        let res = active_model.update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let res = seguimiento_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.rows_affected > 0)
    }
}

