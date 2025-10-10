use async_trait::async_trait;
use domain::models::campania::{Campania, NewCampania, UpdateCampania};
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{campania as campania_entity};
use application::ports::campania_repository::CampaniaRepository;
 use application::AppError;


pub struct SeaOrmCampaniaRepository {
    db: DatabaseConnection,
}

impl SeaOrmCampaniaRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: campania_entity::Model) -> Campania {
        // Convert DB model -> domain model
        use chrono::Utc;
        
        // Convertir DateTimeWithTimeZone a DateTime<Utc>
        let fecha_inicio = m.fecha_inicio.map(|dt| {
            dt.with_timezone(&Utc)
        });
        let fecha_fin = m.fecha_fin.map(|dt| {
            dt.with_timezone(&Utc)
        });
        
        Campania {
            id_campania: m.id_campania,
            id_tipo_campania: m.id_tipo_campania,
            titulo: m.titulo.unwrap_or_default(),
            descripcion: m.descripcion,
            fecha_inicio,
            fecha_fin,
            lugar: m.lugar,
            organizador: m.organizador,
            estado: m.estado,
        }
    }
}

#[async_trait]
impl CampaniaRepository for SeaOrmCampaniaRepository {
    async fn list(&self) -> Result<Vec<Campania>, AppError> {
        let res = campania_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Option<Campania>, AppError> {
        let m = campania_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(m.map(Self::from_model))
    }
    async fn create(&self, new: NewCampania) -> Result<Campania, AppError> {
        use chrono::{DateTime, FixedOffset};
        
        // Convertir DateTime<Utc> a DateTimeWithTimeZone si es necesario
        let fecha_inicio = new.fecha_inicio.map(|dt| {
            DateTime::<FixedOffset>::from(dt)
        });
        let fecha_fin = new.fecha_fin.map(|dt| {
            DateTime::<FixedOffset>::from(dt)
        });
        
        let active_model = campania_entity::ActiveModel {
            id_campania: Set(Uuid::new_v4()),
            id_tipo_campania: Set(new.id_tipo_campania),
            titulo: Set(Some(new.titulo)),
            descripcion: Set(new.descripcion),
            fecha_inicio: Set(fecha_inicio),
            fecha_fin: Set(fecha_fin),
            lugar: Set(new.lugar),
            organizador: Set(new.organizador),
            estado: Set(new.estado),
        };
        let res = active_model.insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(res))
    }
    async fn update(&self, id: Uuid, update: UpdateCampania) -> Result<Campania, AppError> {
        let existing = campania_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
            
        if let Some(existing) = existing {
            use chrono::{DateTime, FixedOffset};
            let mut campania: campania_entity::ActiveModel = existing.into_active_model();
            
            if let Some(titulo) = update.titulo {
                campania.titulo = Set(Some(titulo));
            }
            if let Some(descripcion) = update.descripcion {
                campania.descripcion = Set(Some(descripcion));
            }
            if let Some(fecha_inicio) = update.fecha_inicio {
                let fecha_inicio_fixed = DateTime::<FixedOffset>::from(fecha_inicio);
                campania.fecha_inicio = Set(Some(fecha_inicio_fixed));
            }
            if let Some(fecha_fin) = update.fecha_fin {
                let fecha_fin_fixed = DateTime::<FixedOffset>::from(fecha_fin);
                campania.fecha_fin = Set(Some(fecha_fin_fixed));
            }
            if let Some(lugar) = update.lugar {
                campania.lugar = Set(Some(lugar));
            }
            if let Some(organizador) = update.organizador {
                campania.organizador = Set(Some(organizador));
            }
            if let Some(estado) = update.estado {
                campania.estado = Set(Some(estado));
            }

            let updated = campania.update(&self.db)
                .await
                .map_err(|e| AppError::DbError(e.to_string()))?;
            Ok(Self::from_model(updated))
        } else {
            Err(AppError::NotFound("Campania not found for update".to_string()))
        }
    }
    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let res = campania_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
            
        if res.rows_affected == 1 {
            Ok(())
        } else {
            Err(AppError::NotFound("Campania not found for deletion".to_string()))
        }
    }
}