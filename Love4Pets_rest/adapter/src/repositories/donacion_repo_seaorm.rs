use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};
use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::DateTime;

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
            metodo_pago: model.metodo_pago
                .and_then(|s| serde_json::from_str(&format!("\"{}\"", s)).ok())
                .unwrap_or_default(),
            estado_pago: model.estado_pago
                .and_then(|s| serde_json::from_str(&format!("\"{}\"", s)).ok())
                .unwrap_or_default(),
            stripe_payment_intent_id: model.stripe_payment_intent_id,
            stripe_charge_id: model.stripe_charge_id,
            fecha_pago_completado: model.fecha_pago_completado
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc)),
            error_pago: model.error_pago,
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

        let metodo_pago = new.metodo_pago.unwrap_or_default();
        let metodo_pago_str = serde_json::to_string(&metodo_pago)
            .unwrap_or_else(|_| "\"Stripe\"".to_string())
            .trim_matches('"').to_string();

        let active_model = donacion::ActiveModel {
            id_donacion: Set(Uuid::new_v4()),
            monto: Set(Some(monto_decimal)),
            fecha: Set(new.fecha.map(|dt| dt.into())),
            id_usuario: Set(new.id_usuario),
            id_causa_urgente: Set(new.id_causa_urgente),
            metodo_pago: Set(Some(metodo_pago_str)),
            estado_pago: Set(Some("Pendiente".to_string())),
            stripe_payment_intent_id: Set(None),
            stripe_charge_id: Set(None),
            fecha_pago_completado: Set(None),
            error_pago: Set(None),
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

        if let Some(estado) = upd.estado_pago {
            let estado_str = serde_json::to_string(&estado)
                .unwrap_or_else(|_| "\"Pendiente\"".to_string())
                .trim_matches('"').to_string();
            active_model.estado_pago = Set(Some(estado_str));
        }

        if upd.stripe_payment_intent_id.is_some() {
            active_model.stripe_payment_intent_id = Set(upd.stripe_payment_intent_id);
        }

        if upd.stripe_charge_id.is_some() {
            active_model.stripe_charge_id = Set(upd.stripe_charge_id);
        }

        if let Some(fecha_completado) = upd.fecha_pago_completado {
            active_model.fecha_pago_completado = Set(Some(fecha_completado.to_rfc3339()));
        }

        if upd.error_pago.is_some() {
            active_model.error_pago = Set(upd.error_pago);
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
