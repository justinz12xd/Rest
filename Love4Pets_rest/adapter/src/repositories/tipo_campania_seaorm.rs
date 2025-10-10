use async_trait::async_trait;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use uuid::Uuid;
use entity::entities::{tipo_campania as tipo_campania_entity};
use application::ports::tipo_campania_repository::TipoCampaniaRepository;
use application::AppError;
use domain::models::tipo_campania::{TipoCampania, NewTipoCampania, UpdateTipoCampania};

pub struct SeaOrmTipoCampaniaRepository {
    db: DatabaseConnection,
}

impl SeaOrmTipoCampaniaRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: tipo_campania_entity::Model) -> TipoCampania {
        // Convert DB model -> domain model
        TipoCampania {
            id_tipo_campania: m.id_tipo_campania,
            nombre: m.nombre.unwrap_or_default(),
            descripcion: m.descripcion,
        }
    }
}

#[async_trait]
impl TipoCampaniaRepository for SeaOrmTipoCampaniaRepository {
    async fn list(&self) -> Result<Vec<TipoCampania>, AppError> {
        let res = tipo_campania_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<TipoCampania>, AppError> {
        let m = tipo_campania_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(m.map(Self::from_model))
    }

    async fn create(&self, new: NewTipoCampania) -> Result<TipoCampania, AppError> {
        let active_model = tipo_campania_entity::ActiveModel {
            id_tipo_campania: Set(Uuid::new_v4()),
            nombre: Set(Some(new.nombre)),
            descripcion: Set(new.descripcion),
        };
        let res = active_model.insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, upd: UpdateTipoCampania) -> Result<TipoCampania, AppError> {
        let model = tipo_campania_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound("TipoCampania".into()))?;
        
        let mut active_model: tipo_campania_entity::ActiveModel = model.into_active_model();
        
        if let Some(nombre) = upd.nombre {
            active_model.nombre = Set(Some(nombre));
        }
        if upd.descripcion.is_some() {
            active_model.descripcion = Set(upd.descripcion);
        }
        
        let res = active_model.update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let res = tipo_campania_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.rows_affected > 0)
    }
}




