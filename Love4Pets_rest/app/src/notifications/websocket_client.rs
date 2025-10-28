use reqwest::Client;
use serde::Serialize;
use serde_json::json;
use std::time::Duration;
use tracing::{info, error, warn};
use uuid::Uuid;

use super::{EventType, ResourceCategory, WebSocketEvent};

/// Cliente para enviar notificaciones al servidor WebSocket
#[derive(Clone)]
pub struct WebSocketNotifier {
    client: Client,
    websocket_url: Option<String>,
}

impl WebSocketNotifier {
    /// Crea una nueva instancia del notificador WebSocket
    pub fn new(websocket_url: Option<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("Failed to create HTTP client for WebSocket notifications");

        Self {
            client,
            websocket_url,
        }
    }

    /// Verifica si las notificaciones están habilitadas
    pub fn is_enabled(&self) -> bool {
        self.websocket_url.is_some()
    }

    /// Envía una notificación genérica al WebSocket
    async fn send_notification<T: Serialize>(
        &self,
        category: ResourceCategory,
        event_type: EventType,
        payload: T,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(base_url) = &self.websocket_url {
            let url = format!("{}/webhooks/{}", base_url, category.endpoint());
            let event = WebSocketEvent::new(event_type, payload);

            info!("📡 Sending WebSocket notification: {} to {}", event_type.as_str(), url);

            match self.client.post(&url).json(&event).send().await {
                Ok(response) => {
                    if response.status().is_success() {
                        info!("✅ WebSocket notification sent successfully: {}", event_type.as_str());
                    } else {
                        error!(
                            "❌ WebSocket notification failed with status {}: {}",
                            response.status(),
                            event_type.as_str()
                        );
                    }
                }
                Err(e) => {
                    error!("❌ Error sending WebSocket notification: {}", e);
                }
            }
        } else {
            warn!("⚠️ WebSocket URL not configured, skipping notification: {}", event_type.as_str());
        }

        Ok(())
    }

    // ============================================================================
    // NOTIFICACIONES PARA ANIMALES
    // ============================================================================

    /// Notifica la creación de un animal
    pub async fn notify_animal_created<T: Serialize>(&self, animal: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Animals,
            EventType::AnimalCreated,
            animal,
        ).await {
            error!("Error notifying animal creation: {}", e);
        }
    }

    /// Notifica la actualización de un animal
    pub async fn notify_animal_updated<T: Serialize>(&self, animal: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Animals,
            EventType::AnimalUpdated,
            animal,
        ).await {
            error!("Error notifying animal update: {}", e);
        }
    }

    /// Notifica la eliminación de un animal
    pub async fn notify_animal_deleted(&self, id_animal: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Animals,
            EventType::AnimalDeleted,
            json!({ "id_animal": id_animal }),
        ).await {
            error!("Error notifying animal deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA PUBLICACIONES
    // ============================================================================

    /// Notifica la creación de una publicación
    pub async fn notify_publicacion_created<T: Serialize>(&self, publicacion: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Publicaciones,
            EventType::PublicacionCreated,
            publicacion,
        ).await {
            error!("Error notifying publicacion creation: {}", e);
        }
    }

    /// Notifica la actualización de una publicación
    pub async fn notify_publicacion_updated<T: Serialize>(&self, publicacion: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Publicaciones,
            EventType::PublicacionUpdated,
            publicacion,
        ).await {
            error!("Error notifying publicacion update: {}", e);
        }
    }

    /// Notifica la eliminación de una publicación
    pub async fn notify_publicacion_deleted(&self, id_publicacion: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Publicaciones,
            EventType::PublicacionDeleted,
            json!({ "id_publicacion": id_publicacion }),
        ).await {
            error!("Error notifying publicacion deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA ADOPCIONES
    // ============================================================================

    /// Notifica la creación de una adopción
    pub async fn notify_adopcion_created<T: Serialize>(&self, adopcion: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Adopciones,
            EventType::AdopcionCreated,
            adopcion,
        ).await {
            error!("Error notifying adopcion creation: {}", e);
        }
    }

    /// Notifica la actualización de una adopción
    pub async fn notify_adopcion_updated<T: Serialize>(&self, adopcion: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Adopciones,
            EventType::AdopcionUpdated,
            adopcion,
        ).await {
            error!("Error notifying adopcion update: {}", e);
        }
    }

    /// Notifica la eliminación de una adopción
    pub async fn notify_adopcion_deleted(&self, id_adopcion: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Adopciones,
            EventType::AdopcionDeleted,
            json!({ "id_adopcion": id_adopcion }),
        ).await {
            error!("Error notifying adopcion deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA REFUGIOS
    // ============================================================================

    /// Notifica la creación de un refugio
    pub async fn notify_refugio_created<T: Serialize>(&self, refugio: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Refugios,
            EventType::RefugioCreated,
            refugio,
        ).await {
            error!("Error notifying refugio creation: {}", e);
        }
    }

    /// Notifica la actualización de un refugio
    pub async fn notify_refugio_updated<T: Serialize>(&self, refugio: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Refugios,
            EventType::RefugioUpdated,
            refugio,
        ).await {
            error!("Error notifying refugio update: {}", e);
        }
    }

    /// Notifica la eliminación de un refugio
    pub async fn notify_refugio_deleted(&self, id_refugio: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Refugios,
            EventType::RefugioDeleted,
            json!({ "id_refugio": id_refugio }),
        ).await {
            error!("Error notifying refugio deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA CAMPAÑAS
    // ============================================================================

    /// Notifica la creación de una campaña
    pub async fn notify_campania_created<T: Serialize>(&self, campania: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Campanias,
            EventType::CampaniaCreated,
            campania,
        ).await {
            error!("Error notifying campania creation: {}", e);
        }
    }

    /// Notifica la actualización de una campaña
    pub async fn notify_campania_updated<T: Serialize>(&self, campania: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Campanias,
            EventType::CampaniaUpdated,
            campania,
        ).await {
            error!("Error notifying campania update: {}", e);
        }
    }

    /// Notifica la eliminación de una campaña
    pub async fn notify_campania_deleted(&self, id_campania: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Campanias,
            EventType::CampaniaDeleted,
            json!({ "id_campania": id_campania }),
        ).await {
            error!("Error notifying campania deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA CAUSAS URGENTES
    // ============================================================================

    /// Notifica la creación de una causa urgente
    pub async fn notify_causa_urgente_created<T: Serialize>(&self, causa: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::CausasUrgentes,
            EventType::CausaUrgenteCreated,
            causa,
        ).await {
            error!("Error notifying causa urgente creation: {}", e);
        }
    }

    /// Notifica la actualización de una causa urgente
    pub async fn notify_causa_urgente_updated<T: Serialize>(&self, causa: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::CausasUrgentes,
            EventType::CausaUrgenteUpdated,
            causa,
        ).await {
            error!("Error notifying causa urgente update: {}", e);
        }
    }

    /// Notifica la eliminación de una causa urgente
    pub async fn notify_causa_urgente_deleted(&self, id_causa: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::CausasUrgentes,
            EventType::CausaUrgenteDeleted,
            json!({ "id_causa_urgente": id_causa }),
        ).await {
            error!("Error notifying causa urgente deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA DONACIONES
    // ============================================================================

    /// Notifica la creación de una donación
    pub async fn notify_donacion_created<T: Serialize>(&self, donacion: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Donaciones,
            EventType::DonacionCreated,
            donacion,
        ).await {
            error!("Error notifying donacion creation: {}", e);
        }
    }

    /// Notifica la actualización de una donación
    pub async fn notify_donacion_updated<T: Serialize>(&self, donacion: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Donaciones,
            EventType::DonacionUpdated,
            donacion,
        ).await {
            error!("Error notifying donacion update: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA VOLUNTARIOS
    // ============================================================================

    /// Notifica la creación de un voluntario
    pub async fn notify_voluntario_created<T: Serialize>(&self, voluntario: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Voluntarios,
            EventType::VoluntarioCreated,
            voluntario,
        ).await {
            error!("Error notifying voluntario creation: {}", e);
        }
    }

    /// Notifica la actualización de un voluntario
    pub async fn notify_voluntario_updated<T: Serialize>(&self, voluntario: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Voluntarios,
            EventType::VoluntarioUpdated,
            voluntario,
        ).await {
            error!("Error notifying voluntario update: {}", e);
        }
    }

    /// Notifica la eliminación de un voluntario
    pub async fn notify_voluntario_deleted(&self, id_voluntario: Uuid) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Voluntarios,
            EventType::VoluntarioDeleted,
            json!({ "id_voluntario": id_voluntario }),
        ).await {
            error!("Error notifying voluntario deletion: {}", e);
        }
    }

    // ============================================================================
    // NOTIFICACIONES PARA SEGUIMIENTOS
    // ============================================================================

    /// Notifica la creación de un seguimiento
    pub async fn notify_seguimiento_created<T: Serialize>(&self, seguimiento: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Seguimientos,
            EventType::SeguimientoCreated,
            seguimiento,
        ).await {
            error!("Error notifying seguimiento creation: {}", e);
        }
    }

    /// Notifica la actualización de un seguimiento
    pub async fn notify_seguimiento_updated<T: Serialize>(&self, seguimiento: &T) {
        if let Err(e) = self.send_notification(
            ResourceCategory::Seguimientos,
            EventType::SeguimientoUpdated,
            seguimiento,
        ).await {
            error!("Error notifying seguimiento update: {}", e);
        }
    }
}
