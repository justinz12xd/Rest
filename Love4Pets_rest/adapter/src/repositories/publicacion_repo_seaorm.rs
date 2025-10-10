use async_trait::async_trait;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use uuid::Uuid;
use entity::entities::{publicacion as publicacion_entity};
use application::ports::publicacion_repository::PublicacionRepository;
use application::AppError;
use domain::models::publicacion::{Publicacion, NewPublicacion, UpdatePublicacion};
use chrono::Utc;

pub struct SeaOrmPublicacionRepository {
    db: DatabaseConnection,
}

impl SeaOrmPublicacionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: publicacion_entity::Model) -> Publicacion {
        // Convert DB model -> domain model
        Publicacion {
            id_publicacion: m.id_publicacion,
            titulo: m.titulo.unwrap_or_default(),
            descripcion: m.descripcion.unwrap_or_default(),
            fecha_subida: m.fecha_subida.map(|dt| dt.naive_utc().and_utc()),
            estado: m.estado,
            id_usuario: m.id_usuario,
            id_animal: m.id_animal,
        }
    }
}

#[async_trait]
impl PublicacionRepository for SeaOrmPublicacionRepository {
    async fn list(&self) -> Result<Vec<Publicacion>, AppError> {
        let res = publicacion_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Publicacion>, AppError> {
        let m = publicacion_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(m.map(Self::from_model))
    }

    async fn create(&self, new: NewPublicacion) -> Result<Publicacion, AppError> {
        let active_model = publicacion_entity::ActiveModel {
            id_publicacion: Set(Uuid::new_v4()),
            titulo: Set(Some(new.titulo)),
            descripcion: Set(Some(new.descripcion)),
            fecha_subida: Set(Some(Utc::now().into())),
            estado: Set(new.estado),
            id_usuario: Set(new.id_usuario),
            id_animal: Set(new.id_animal),
        };
        let res = active_model.insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, upd: UpdatePublicacion) -> Result<Publicacion, AppError> {
        let model = publicacion_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound("Publicacion".into()))?;
        
        let mut active_model: publicacion_entity::ActiveModel = model.into_active_model();
        
        if let Some(titulo) = upd.titulo {
            active_model.titulo = Set(Some(titulo));
        }
        if let Some(descripcion) = upd.descripcion {
            active_model.descripcion = Set(Some(descripcion));
        }
        if let Some(estado) = upd.estado {
            active_model.estado = Set(Some(estado));
        }
        if upd.id_usuario.is_some() {
            active_model.id_usuario = Set(upd.id_usuario);
        }
        if upd.id_animal.is_some() {
            active_model.id_animal = Set(upd.id_animal);
        }
        
        let res = active_model.update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let res = publicacion_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.rows_affected > 0)
    }
}
