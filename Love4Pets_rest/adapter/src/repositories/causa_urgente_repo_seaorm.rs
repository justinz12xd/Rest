use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{causa_urgente as causa_urgente_entity};
use domain::models::causa_urgente::{CausaUrgente, NewCausaUrgente, UpdateCausaUrgente};
use application::ports::causa_urgente_repository::CausaUrgenteRepository;
use application::AppError;
use rust_decimal::Decimal;
use std::str::FromStr;

pub struct SeaOrmCausaUrgenteRepository {
    db: DatabaseConnection,
}

impl SeaOrmCausaUrgenteRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: causa_urgente_entity::Model) -> CausaUrgente {
        // Convert DB model -> domain model
        // Parse fotos from JSON string to Vec<String>
        let fotos = m.fotos.and_then(|f| {
            serde_json::from_str::<Vec<String>>(&f).ok()
        });
        
        CausaUrgente {
            id_causa_urgente: m.id_causa_urgente,
            titulo: m.titulo.unwrap_or_default(),
            descripcion: m.descripcion,
            meta: Some(m.meta.to_string().parse::<f64>().unwrap_or(0.0)),
            fecha_limite: m.fecha_limite.map(|dt| dt.into()),
            id_refugio: m.id_refugio,
            id_animal: m.id_animal,
            fotos,
        }
    }
}

#[async_trait]
impl CausaUrgenteRepository for SeaOrmCausaUrgenteRepository {
    async fn list(&self) -> Result<Vec<CausaUrgente>, AppError> {
        let res = causa_urgente_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<CausaUrgente, AppError> {
        let m = causa_urgente_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Causa urgente not found".to_string()))?;
        Ok(Self::from_model(m))
    }

    async fn create(&self, new_causa_urgente: NewCausaUrgente) -> Result<CausaUrgente, AppError> {
        let meta_decimal = if let Some(meta_value) = new_causa_urgente.meta {
            Decimal::from_str(&meta_value.to_string())
                .map_err(|e| AppError::Validation(format!("Invalid meta value: {}", e)))?
        } else {
            Decimal::from_str("0.0").unwrap()
        };
        
        // Convert Vec<String> to JSON string for database
        let fotos_json = new_causa_urgente.fotos.map(|f| {
            serde_json::to_string(&f).unwrap_or_else(|_| "[]".to_string())
        });
        
        let active_model = causa_urgente_entity::ActiveModel {
            id_causa_urgente: Set(Uuid::new_v4()),
            titulo: Set(Some(new_causa_urgente.titulo)),
            descripcion: Set(new_causa_urgente.descripcion),
            meta: Set(meta_decimal),
            fecha_limite: Set(new_causa_urgente.fecha_limite.map(|dt| dt.into())),
            id_refugio: Set(new_causa_urgente.id_refugio),
            id_animal: Set(new_causa_urgente.id_animal),
            fotos: Set(fotos_json),
        };
        
        let res = active_model
            .insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, update: UpdateCausaUrgente) -> Result<CausaUrgente, AppError> {
        let mut model = causa_urgente_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Causa urgente not found for update".to_string()))?;

        if let Some(titulo) = update.titulo {
            model.titulo = Some(titulo);
        }
        if let Some(descripcion) = update.descripcion {
            model.descripcion = Some(descripcion);
        }
        if let Some(meta) = update.meta {
            model.meta = Decimal::from_str(&meta.to_string())
                .map_err(|e| AppError::Validation(format!("Invalid meta value: {}", e)))?;
        }
        if let Some(fecha_limite) = update.fecha_limite {
            model.fecha_limite = Some(fecha_limite.into());
        }
        if let Some(id_refugio) = update.id_refugio {
            model.id_refugio = Some(id_refugio);
        }
        if let Some(id_animal) = update.id_animal {
            model.id_animal = Some(id_animal);
        }
        if let Some(fotos) = update.fotos {
            // Convert Vec<String> to JSON string for database
            model.fotos = Some(serde_json::to_string(&fotos).unwrap_or_else(|_| "[]".to_string()));
        }

        let active_model = model.into_active_model();
        let updated = active_model
            .update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        Ok(Self::from_model(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let res = causa_urgente_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        if res.rows_affected == 0 {
            Err(AppError::NotFound("Causa urgente not found for deletion".to_string()))
        } else {
            Ok(())
        }
    }
}