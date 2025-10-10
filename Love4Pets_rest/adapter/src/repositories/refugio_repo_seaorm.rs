use async_trait::async_trait;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use uuid::Uuid;
use entity::entities::{refugio as refugio_entity};
use application::ports::refugio_repository::RefugioRepository;
use application::AppError;
use domain::models::refugio::{Refugio, NewRefugio, UpdateRefugio};


pub struct SeaOrmRefugioRepository {
    db: DatabaseConnection,
}

impl SeaOrmRefugioRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        SeaOrmRefugioRepository { db }
    }
    fn from_model(m: refugio_entity::Model) -> Refugio {
        // Convert DB model -> domain model
        Refugio {
            id_refugio: m.id_refugio,
            nombre: m.nombre,
            direccion: m.direccion,
            telefono: m.telefono,
            descripcion: m.descripcion,
        }
    }
}
#[async_trait]
impl RefugioRepository for SeaOrmRefugioRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Refugio, AppError> {
        let model = refugio_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Refugio not found".to_string()))?;

        Ok(Self::from_model(model))
    }

    async fn create(&self, refugio: NewRefugio) -> Result<Refugio, AppError> {
        let model = refugio_entity::ActiveModel {
            id_refugio: Set(Uuid::new_v4()),
            nombre: Set(refugio.nombre),
            direccion: Set(refugio.direccion),
            telefono: Set(refugio.telefono),
            descripcion: Set(refugio.descripcion),
        }
        .insert(&self.db)
        .await
        .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(model))
    }

    async fn update(&self, id: Uuid, refugio: UpdateRefugio) -> Result<Refugio, AppError> {
        let mut refugio_active = refugio_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Refugio not found".to_string()))?
            .into_active_model();

        if let Some(nombre) = refugio.nombre {
            refugio_active.nombre = Set(nombre);
        }
        if let Some(direccion) = refugio.direccion {
            refugio_active.direccion = Set(direccion);
        }
        if let Some(telefono) = refugio.telefono {
            refugio_active.telefono = Set(telefono);
        }
        if let Some(descripcion) = refugio.descripcion {
            refugio_active.descripcion = Set(Some(descripcion));
        }

        let model = refugio_active
            .update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(model))
    }

    async fn list(&self) -> Result<Vec<Refugio>, AppError> {
        let models = refugio_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(models.into_iter().map(Self::from_model).collect())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        refugio_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(())
    }
}



