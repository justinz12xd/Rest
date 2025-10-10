use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{voluntario as voluntario_entity};
use domain::models::voluntario::{Voluntario, NewVoluntario, UpdateVoluntario};
use application::ports::voluntario_repository::VoluntarioRepository;
use application::AppError;

pub struct SeaOrmVoluntarioRepository {
    db: DatabaseConnection,
}   

impl SeaOrmVoluntarioRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: voluntario_entity::Model) -> Voluntario {
        // Convert DB model -> domain model
        Voluntario {
            id_voluntario: m.id_voluntario,
            estado: m.estado.unwrap_or_default(),
            rol: m.rol.unwrap_or_default(),
            id_campania: m.id_campania.unwrap_or_default(),
            id_usuario: m.id_usuario.unwrap_or_default(),
        }
    }
}

#[async_trait]
impl VoluntarioRepository for SeaOrmVoluntarioRepository {
    async fn list(&self) -> Result<Vec<Voluntario>, AppError> {
        let res = voluntario_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Voluntario, AppError> {
        let m = voluntario_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Voluntario not found".to_string()))?;
        Ok(Self::from_model(m))
    }
    async fn create(&self, new: NewVoluntario) -> Result<Voluntario, AppError> {
        let active_model = voluntario_entity::ActiveModel {
            id_voluntario: Set(Uuid::new_v4()),
            estado: Set(Some(new.estado)),
            rol: Set(Some(new.rol)),
            id_campania: Set(Some(new.id_campania)),
            id_usuario: Set(Some(new.id_usuario)),
        };
        let res = active_model.insert(&self.db).await.map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }
    async fn update(&self, id: Uuid, update: UpdateVoluntario) -> Result<Voluntario, AppError> {
        let mut voluntario: voluntario_entity::ActiveModel = voluntario_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Voluntario not found".to_string()))?
            .into_active_model();

        if let Some(estado) = update.estado {
            voluntario.estado = Set(Some(estado));
        }
        if let Some(rol) = update.rol {
            voluntario.rol = Set(Some(rol));
        }
        if let Some(id_campania) = update.id_campania {
            voluntario.id_campania = Set(Some(id_campania));
        }
        if let Some(id_usuario) = update.id_usuario {
            voluntario.id_usuario = Set(Some(id_usuario));
        }
        let res = voluntario.update(&self.db).await.map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let voluntario: voluntario_entity::ActiveModel = voluntario_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Voluntario not found".to_string()))?
            .into_active_model();
        voluntario.delete(&self.db).await.map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(())
    }
}