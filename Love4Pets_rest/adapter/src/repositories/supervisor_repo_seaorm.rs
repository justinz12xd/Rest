use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{supervisor as supervisor_entity};
use domain::models::supervisor::{Supervisor, NewSupervisor, UpdateSupervisor};
use application::ports::supervisor_repository::SupervisorRepository;
use application::AppError;

pub struct SeaOrmSupervisorRepository {
    db: DatabaseConnection,
}

impl SeaOrmSupervisorRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    // ✨ Mapper simple - tipos coinciden
    fn from_model(m: supervisor_entity::Model) -> Supervisor {
        Supervisor {
            id_supervisor: m.id_supervisor,
            nombre: m.nombre,
            total_animales: m.total_animales,
            id_refugio: m.id_refugio,
            id_animal: m.id_animal,
        }
    }
}

#[async_trait]
impl SupervisorRepository for SeaOrmSupervisorRepository {
    async fn list(&self) -> Result<Vec<Supervisor>, AppError> {
        let res = supervisor_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Supervisor, AppError> {
        let m = supervisor_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Supervisor not found".to_string()))?;
        Ok(Self::from_model(m))
    }

    async fn create(&self, new_supervisor: NewSupervisor) -> Result<Supervisor, AppError> {
        let active_model = supervisor_entity::ActiveModel {
            id_supervisor: Set(Uuid::new_v4()),
            nombre: Set(new_supervisor.nombre),
            total_animales: Set(new_supervisor.total_animales),
            id_refugio: Set(new_supervisor.id_refugio),
            id_animal: Set(new_supervisor.id_animal),
        };
        
        let res = active_model
            .insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        Ok(Self::from_model(res))
    }

    async fn update(&self, id: Uuid, update: UpdateSupervisor) -> Result<Supervisor, AppError> {
        let mut model = supervisor_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Supervisor not found for update".to_string()))?;
        
        // Actualizar solo campos presentes
        if let Some(nombre) = update.nombre {
            model.nombre = nombre;
        }
        if let Some(total) = update.total_animales {
            model.total_animales = Some(total);
        }
        if update.id_refugio.is_some() {
            model.id_refugio = update.id_refugio;
        }
        if update.id_animal.is_some() {
            model.id_animal = update.id_animal;
        }
        
        let active_model = model.into_active_model();
        let updated = active_model
            .update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        Ok(Self::from_model(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let res = supervisor_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        if res.rows_affected == 0 {
            Err(AppError::NotFound("Supervisor not found for deletion".to_string()))
        } else {
            Ok(())
        }
    }
}