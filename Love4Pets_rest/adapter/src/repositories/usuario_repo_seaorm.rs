use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{usuario as usuario_entity};
use domain::models::usuario::{Usuario, NewUsuario, UpdateUsuario};
use application::ports::usuario_repository::UsuarioRepository;
use application::AppError;
use chrono::{Utc, NaiveDate};


pub struct SeaOrmUsuarioRepository {
    db: DatabaseConnection,
}

impl SeaOrmUsuarioRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: usuario_entity::Model) -> Usuario {
        // Convert DB model -> domain model
        Usuario {
            id_usuario: m.id_usuario,
            nombre: m.nombre,
            email: m.email,
            contrasenia: m.contrasenia,
            telefono: m.telefono,
            direccion: m.direccion,
            fecha_registro: m.fecha_registro.map(|date| date.and_hms_opt(0, 0, 0).unwrap().and_utc()),
            rol: m.rol,
            id_refugio: m.id_refugio,
        }
    }
}

#[async_trait]
impl UsuarioRepository for SeaOrmUsuarioRepository {
    async fn list(&self) -> Result<Vec<Usuario>, AppError> {
        let res = usuario_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Usuario, AppError> {
        let m = usuario_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Usuario not found".to_string()))?;
        Ok(Self::from_model(m))
    }
    
    async fn find_by_email(&self, email: &str) -> Result<Usuario, AppError> {
        use sea_orm::ColumnTrait;
        use sea_orm::QueryFilter;
        
        let m = usuario_entity::Entity::find()
            .filter(usuario_entity::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound("Usuario not found".to_string()))?;
        
        Ok(Self::from_model(m))
    }
    
    async fn create(&self, new: NewUsuario) -> Result<Usuario, AppError> {
        let fecha_registro = Utc::now().date_naive();
        let active_model = usuario_entity::ActiveModel {
            id_usuario: Set(Uuid::new_v4()),
            nombre: Set(new.nombre),
            email: Set(new.email),
            contrasenia: Set(new.contrasenia),
            telefono: Set(new.telefono),
            direccion: Set(new.direccion),
            fecha_registro: Set(Some(fecha_registro)),
            rol: Set(new.rol.or(Some("normal".to_string()))),
            id_refugio: Set(new.id_refugio),
        };
        let res = active_model.insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }
    async fn update(&self, id: Uuid, upd: UpdateUsuario) -> Result<Usuario, AppError> {
        let mut model = usuario_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Usuario not found for update".to_string()))?;
        
        if let Some(nombre) = upd.nombre {
            model.nombre = nombre;
        }
        if let Some(email) = upd.email {
            model.email = email;
        }
        if let Some(contrasenia) = upd.contrasenia {
            model.contrasenia = contrasenia;
        }
        if let Some(telefono) = upd.telefono {
            model.telefono = Some(telefono);
        }
        if let Some(direccion) = upd.direccion {
            model.direccion = Some(direccion);
        }
        if let Some(fecha_registro_str) = upd.fecha_registro {
            // Parsear la fecha string a NaiveDate
            if let Ok(parsed_date) = NaiveDate::parse_from_str(&fecha_registro_str, "%Y-%m-%d") {
                model.fecha_registro = Some(parsed_date);
            }
        }

        let active_model: usuario_entity::ActiveModel = model.into_active_model();
        let res = active_model.update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        Ok(Self::from_model(res))
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let model = usuario_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or(AppError::NotFound("Usuario not found for deletion".to_string()))?;
        
        let active_model: usuario_entity::ActiveModel = model.into_active_model();
        active_model.delete(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        
        Ok(())
    }

}