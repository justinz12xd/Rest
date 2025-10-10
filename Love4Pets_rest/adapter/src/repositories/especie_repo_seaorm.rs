use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{especie as especie_entity};
use domain::models::especie::{Especie, NewEspecie, UpdateEspecie};
use application::ports::especie_repository::EspecieRepository;
use application::AppError;

pub struct SeaOrmEspecieRepository {
    db: DatabaseConnection,
}

impl SeaOrmEspecieRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: especie_entity::Model) -> Especie {
        // Convert DB model -> domain model
        Especie {
            id_especie: m.id_especie,
            nombre: m.nombre,
        }
    }
}

#[async_trait]
impl EspecieRepository for SeaOrmEspecieRepository {
    async fn list(&self) -> Result<Vec<Especie>, AppError> {
        let res = especie_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Especie, AppError> {
        let m = especie_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Especie not found".to_string()))?;
        Ok(Self::from_model(m))
    }

    async fn create(&self, new: NewEspecie) -> Result<Especie, AppError> {
        let active_model = especie_entity::ActiveModel {
            id_especie: Set(Uuid::new_v4()),
            nombre: Set(new.nombre),
        };
        let res = active_model.insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, upd: UpdateEspecie) -> Result<Especie, AppError> {
        let mut model = especie_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Especie not found for update".to_string()))?;
        
        if let Some(nombre) = upd.nombre {
            model.nombre = nombre;
        }
        let active_model: especie_entity::ActiveModel = model.into_active_model();
        let updated = active_model.update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let res = especie_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        if res.rows_affected == 0 {
            Err(AppError::NotFound("Especie not found for deletion".to_string()))
        } else {
            Ok(())
        }
    }
}