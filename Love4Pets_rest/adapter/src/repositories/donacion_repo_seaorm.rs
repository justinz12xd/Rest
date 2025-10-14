use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};
use uuid::Uuid;
use rust_decimal::Decimal;

use application::{
    error::AppError,
    ports::donacion_repository::DonacionRepository,
};
use domain::models::donacion::{Donacion, NewDonacion, UpdateDonacion};
use entity::entities::donacion::{self, Entity as DonacionEntity};

pub struct SeaOrmDonacionRepository {
    db: DatabaseConnection,
}

impl SeaOrmDonacionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(model: donacion::Model) -> Donacion {
        Donacion {
            id_donacion: model.id_donacion,
            monto: model.monto.map(|d| d.to_string().parse::<f64>().unwrap_or(0.0)).unwrap_or(0.0),
            fecha: model.fecha.map(|dt| dt.naive_utc().and_utc()),
            id_usuario: model.id_usuario,
            id_causa_urgente: model.id_causa_urgente,
            estado_donacion: model.estado_donacion,
        }
    }
}

#[async_trait]
impl DonacionRepository for SeaOrmDonacionRepository {
    async fn list(&self) -> Result<Vec<Donacion>, AppError> {
        let donaciones = DonacionEntity::find()
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(donaciones.into_iter().map(Self::from_model).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Donacion>, AppError> {
        let donacion = DonacionEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(donacion.map(Self::from_model))
    }

    async fn create(&self, new: NewDonacion) -> Result<Donacion, AppError> {
        let monto_decimal = Decimal::try_from(new.monto)
            .map_err(|e| AppError::Validation(format!("Invalid monto: {}", e)))?;

        let active_model = donacion::ActiveModel {
            id_donacion: Set(Uuid::new_v4()),
            monto: Set(Some(monto_decimal)),
            fecha: Set(new.fecha.map(|dt| dt.into())),
            id_usuario: Set(new.id_usuario),
            id_causa_urgente: Set(new.id_causa_urgente),
            estado_donacion: Set(Some("pendiente".to_string())),
        };

        let model = active_model
            .insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(model))
    }

    async fn update(&self, id: Uuid, upd: UpdateDonacion) -> Result<Donacion, AppError> {
        let existing = DonacionEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Donacion with id {} not found", id)))?;

        let mut active_model: donacion::ActiveModel = existing.into();

        if let Some(monto) = upd.monto {
            let monto_decimal = Decimal::try_from(monto)
                .map_err(|e| AppError::Validation(format!("Invalid monto: {}", e)))?;
            active_model.monto = Set(Some(monto_decimal));
        }

        if let Some(fecha) = upd.fecha {
            active_model.fecha = Set(Some(fecha.into()));
        }

        if upd.id_usuario.is_some() {
            active_model.id_usuario = Set(upd.id_usuario);
        }

        if upd.id_causa_urgente.is_some() {
            active_model.id_causa_urgente = Set(upd.id_causa_urgente);
        }

        if let Some(estado) = upd.estado_donacion {
            active_model.estado_donacion = Set(Some(estado));
        }

        let updated = active_model
            .update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result = DonacionEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(result.rows_affected > 0)
    }
}
