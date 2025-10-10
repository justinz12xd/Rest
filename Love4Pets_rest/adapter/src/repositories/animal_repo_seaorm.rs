use async_trait::async_trait;
use uuid::Uuid;
use sea_orm::{DatabaseConnection, EntityTrait, Set, ActiveModelTrait, IntoActiveModel};
use entity::entities::{animal as animal_entity};
use domain::models::animal::{Animal, NewAnimal, UpdateAnimal};
use application::ports::animal_repository::AnimalRepository;
use application::AppError;

pub struct SeaOrmAnimalRepository {
    db: DatabaseConnection,
}

impl SeaOrmAnimalRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(m: animal_entity::Model) -> Animal {
        // Convert DB model -> domain model
        let edad = m.edad.and_then(|s| s.parse::<i32>().ok());
        let fotos = m.fotos.and_then(|raw| {
            serde_json::from_str::<Vec<String>>(&raw).ok().or_else(|| {
                let parts: Vec<String> = raw.split(',')
                    .map(|p| p.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if parts.is_empty() { None } else { Some(parts) }
            })
        });
        Animal {
            id_animal: m.id_animal,
            nombre: m.nombre,
            id_especie: m.id_especie,
            especie: None, // nombre de especie no cargado; se podría hacer join si se necesita
            edad,
            estado: m.estado,
            descripcion: m.descripcion,
            fotos,
            estado_adopcion: m.estado_adopcion,
            id_refugio: m.id_refugio,
        }
    }
}

#[async_trait]
impl AnimalRepository for SeaOrmAnimalRepository {
    async fn list(&self) -> Result<Vec<Animal>, AppError> {
        let res = animal_entity::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(res.into_iter().map(Self::from_model).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Option<Animal>, AppError> {
        let m = animal_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(m.map(Self::from_model))
    }

    async fn create(&self, native: NewAnimal) -> Result<Animal, AppError> {
    let id_especie = native.id_especie; // ya viene como Option<Uuid>
        let fotos_serialized = native
            .fotos
            .as_ref()
            .map(|v| serde_json::to_string(v).unwrap_or_default());

        let am = animal_entity::ActiveModel {
            id_animal: Set(Uuid::new_v4()),
            nombre: Set(native.nombre),
            id_especie: Set(id_especie),
            edad: Set(native.edad.map(|e| e.to_string())),
            estado: Set(native.estado.or(Some("disponible".to_string()))),
            descripcion: Set(native.descripcion),
            fotos: Set(fotos_serialized),
            estado_adopcion: Set(native.estado_adopcion.or(Some("pendiente".to_string()))),
            id_refugio: Set(native.id_refugio),
        };
        let inserted = am
            .insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;
        Ok(Self::from_model(inserted))
    }

    async fn update(&self, id: Uuid, upd: UpdateAnimal) -> Result<Animal, AppError> {
        let existing = animal_entity::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        if let Some(existing) = existing {
            let mut am = existing.into_active_model();

            if let Some(nombre) = upd.nombre { am.nombre = Set(nombre); }
            if let Some(id_especie) = upd.id_especie { am.id_especie = Set(Some(id_especie)); }
            if let Some(edad) = upd.edad { am.edad = Set(Some(edad.to_string())); }
            if let Some(desc) = upd.descripcion { am.descripcion = Set(Some(desc)); }
            if let Some(id_refugio) = upd.id_refugio { am.id_refugio = Set(Some(id_refugio)); }
            if let Some(estado) = upd.estado { am.estado = Set(Some(estado)); }
            if let Some(fotos) = upd.fotos { am.fotos = Set(Some(serde_json::to_string(&fotos).unwrap_or_default())); }
            if let Some(estado_adopcion) = upd.estado_adopcion { am.estado_adopcion = Set(Some(estado_adopcion)); }

            let updated = am
                .update(&self.db)
                .await
                .map_err(|e| AppError::DbError(e.to_string()))?;
            Ok(Self::from_model(updated))
        } else {
            Err(AppError::NotFound("Animal not found for update".to_string()))
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let res = animal_entity::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        if res.rows_affected == 1 {
            Ok(())
        } else {
            Err(AppError::NotFound("Animal not found for deletion".to_string()))
        }
    }
}
