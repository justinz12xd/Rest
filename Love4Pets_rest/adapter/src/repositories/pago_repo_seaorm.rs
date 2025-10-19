use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set, QueryFilter, ColumnTrait, QuerySelect};
use uuid::Uuid;
use rust_decimal::Decimal;

use application::{
    error::AppError,
    ports::pago_repository::PagoRepository,
};
use domain::models::pago::{Pago, NewPago, UpdatePago};
use entity::entities::pago::{self, Entity as PagoEntity};

pub struct SeaOrmPagoRepository {
    db: DatabaseConnection,
}

impl SeaOrmPagoRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn from_model(model: pago::Model) -> Pago {
        Pago {
            id_pago: model.id_pago,
            id_donacion: model.id_donacion,
            monto: model.monto.to_string().parse::<f64>().unwrap_or(0.0),
            metodo_pago: model.metodo_pago,
            estado_pago: model.estado_pago,
            stripe_payment_intent_id: model.stripe_payment_intent_id,
            stripe_charge_id: model.stripe_charge_id,
            fecha_pago_completado: model.fecha_pago_completado.map(|dt| dt.naive_utc().and_utc()),
            error_pago: model.error_pago,
            created_at: model.created_at.map(|dt| dt.naive_utc().and_utc()),
        }
    }
}

#[async_trait]
impl PagoRepository for SeaOrmPagoRepository {
    async fn create_pago(&self, new_pago: NewPago) -> Result<Pago, AppError> {
        let monto_decimal = Decimal::try_from(new_pago.monto)
            .map_err(|e| AppError::Validation(format!("Invalid monto: {}", e)))?;

        let active_model = pago::ActiveModel {
            id_pago: Set(Uuid::new_v4()),
            id_donacion: Set(new_pago.id_donacion),
            monto: Set(monto_decimal),
            metodo_pago: Set(new_pago.metodo_pago),
            estado_pago: Set(new_pago.estado_pago),
            stripe_payment_intent_id: Set(new_pago.stripe_payment_intent_id),
            stripe_charge_id: Set(new_pago.stripe_charge_id),
            fecha_pago_completado: Set(new_pago.fecha_pago_completado.map(|dt| dt.into())),
            error_pago: Set(new_pago.error_pago),
            created_at: Set(new_pago.created_at.map(|dt| dt.into())),
        };

        let model = active_model
            .insert(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(model))
    }

    async fn get_pago(&self, id: Uuid) -> Result<Pago, AppError> {
        let pago = PagoEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Pago with id {} not found", id)))?;

        Ok(Self::from_model(pago))
    }

    async fn update_pago(&self, id: Uuid, update_pago: UpdatePago) -> Result<Pago, AppError> {
        let existing = PagoEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Pago with id {} not found", id)))?;

        let mut active_model: pago::ActiveModel = existing.into();

        if let Some(monto) = update_pago.monto {
            let monto_decimal = Decimal::try_from(monto)
                .map_err(|e| AppError::Validation(format!("Invalid monto: {}", e)))?;
            active_model.monto = Set(monto_decimal);
        }

        if let Some(metodo_pago) = update_pago.metodo_pago {
            active_model.metodo_pago = Set(metodo_pago);
        }

        if let Some(estado_pago) = update_pago.estado_pago {
            active_model.estado_pago = Set(Some(estado_pago));
        }

        if let Some(stripe_payment_intent_id) = update_pago.stripe_payment_intent_id {
            active_model.stripe_payment_intent_id = Set(Some(stripe_payment_intent_id));
        }

        if let Some(stripe_charge_id) = update_pago.stripe_charge_id {
            active_model.stripe_charge_id = Set(Some(stripe_charge_id));
        }

        if let Some(fecha_pago_completado) = update_pago.fecha_pago_completado {
            active_model.fecha_pago_completado = Set(Some(fecha_pago_completado.into()));
        }

        if let Some(error_pago) = update_pago.error_pago {
            active_model.error_pago = Set(Some(error_pago));
        }

        if let Some(created_at) = update_pago.created_at {
            active_model.created_at = Set(Some(created_at.into()));
        }

        if update_pago.id_donacion.is_some() {
            active_model.id_donacion = Set(update_pago.id_donacion);
        }

        let updated = active_model
            .update(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(Self::from_model(updated))
    }

    async fn delete_pago(&self, id: Uuid) -> Result<(), AppError> {
        let result = PagoEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        if result.rows_affected == 0 {
            return Err(AppError::NotFound(format!("Pago with id {} not found", id)));
        }

        Ok(())
    }

    async fn list_pagos(&self, limit: i64, offset: i64) -> Result<Vec<Pago>, AppError> {
        let pagos = PagoEntity::find()
            .limit(limit as u64)
            .offset(offset as u64)
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(pagos.into_iter().map(Self::from_model).collect())
    }

    async fn get_pagos_by_donacion(&self, donacion_id: Uuid) -> Result<Vec<Pago>, AppError> {
        let pagos = PagoEntity::find()
            .filter(pago::Column::IdDonacion.eq(donacion_id))
            .all(&self.db)
            .await
            .map_err(|e| AppError::DbError(e.to_string()))?;

        Ok(pagos.into_iter().map(Self::from_model).collect())
    }
}
