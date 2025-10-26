use reqwest::Client;
use serde_json::Value;
use anyhow::Result;
use tracing::{info, error};

/// Cliente para enviar notificaciones webhook
#[derive(Clone)]
pub struct WebhookClient {
    client: Client,
    webhook_url: Option<String>,
}

impl WebhookClient {
    pub fn new(webhook_url: Option<String>) -> Self {
        Self {
            client: Client::new(),
            webhook_url,
        }
    }

    /// Envía una notificación webhook al servicio de realtime (NestJS + Socket.IO)
    pub async fn notify(&self, event_type: &str, payload: Value, target: Value) -> Result<()> {
        if let Some(url) = &self.webhook_url {
            let body = serde_json::json!({
                "type": event_type,
                "payload": payload,
                "target": target
            });

            info!("Enviando webhook a {}: {}", url, event_type);

            let response = self.client
                .post(url)
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await?;

            if response.status().is_success() {
                info!("Webhook enviado exitosamente: {}", event_type);
            } else {
                error!("Error enviando webhook: {}", response.status());
            }
        }

        Ok(())
    }

    /// Notifica la creación de una adopción
    pub async fn notify_adoption_created(
        &self,
        animal_id: &str,
        adopter_name: &str,
        shelter_id: &str,
    ) -> Result<()> {
        self.notify(
            "adoption.created",
            serde_json::json!({
                "animalId": animal_id,
                "adopterName": adopter_name,
                "shelterId": shelter_id
            }),
            serde_json::json!({
                "room": format!("shelter:{}", shelter_id)
            })
        ).await
    }

    /// Notifica la actualización de un animal
    pub async fn notify_animal_updated(
        &self,
        animal_id: &str,
        shelter_id: &str,
    ) -> Result<()> {
        self.notify(
            "animal.updated",
            serde_json::json!({
                "animalId": animal_id,
                "shelterId": shelter_id
            }),
            serde_json::json!({
                "room": format!("shelter:{}", shelter_id)
            })
        ).await
    }

    /// Notifica la creación de una causa urgente
    pub async fn notify_urgent_cause_created(
        &self,
        cause_id: &str,
        animal_id: &str,
        shelter_id: &str,
    ) -> Result<()> {
        self.notify(
            "urgentCause.created",
            serde_json::json!({
                "causeId": cause_id,
                "animalId": animal_id,
                "shelterId": shelter_id
            }),
            serde_json::json!({
                "room": format!("shelter:{}", shelter_id)
            })
        ).await
    }

    /// Notifica la creación de una donación
    pub async fn notify_donation_created(
        &self,
        donation_id: &str,
        amount: f64,
        campaign_id: Option<String>,
    ) -> Result<()> {
        let target = if let Some(cid) = campaign_id {
            serde_json::json!({
                "room": format!("campaign:{}", cid)
            })
        } else {
            serde_json::json!({
                "room": "global"
            })
        };

        self.notify(
            "donation.created",
            serde_json::json!({
                "donationId": donation_id,
                "amount": amount
            }),
            target
        ).await
    }
}
