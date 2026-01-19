use reqwest::Client;
use serde_json::Value;
use anyhow::Result;
use tracing::{info, error};

/// Cliente para enviar notificaciones webhook
#[derive(Clone)]
pub struct WebhookClient {
    client: Client,
    webhook_url: Option<String>,
    n8n_adoption_pending_url: Option<String>,
    n8n_adoption_accepted_url: Option<String>,
    n8n_adoption_rejected_url: Option<String>,
    /// URL del servicio de pagos para webhooks B2B
    payments_service_url: Option<String>,
}

impl WebhookClient {
    pub fn new(
        webhook_url: Option<String>,
        n8n_adoption_pending_url: Option<String>,
        n8n_adoption_accepted_url: Option<String>,
        n8n_adoption_rejected_url: Option<String>,
        payments_service_url: Option<String>,
    ) -> Self {
        Self {
            client: Client::new(),
            webhook_url,
            n8n_adoption_pending_url,
            n8n_adoption_accepted_url,
            n8n_adoption_rejected_url,
            payments_service_url,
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
    /// Notifica la creación de una adopción (estado: pending/en revisión)
    pub async fn notify_adoption_to_n8n(
        &self,
        adopcion_data: Value,
    ) -> Result<()> {
        if let Some(n8n_url) = &self.n8n_adoption_pending_url {
            info!("Enviando adopción PENDING a n8n: {}", n8n_url);

            let response = self.client
                .post(n8n_url)
                .header("Content-Type", "application/json")
                .json(&adopcion_data)
                .timeout(std::time::Duration::from_secs(10))
                .send()
                .await;

            match response {
                Ok(resp) if resp.status().is_success() => {
                    info!("✅ n8n webhook PENDING enviado exitosamente");
                }
                Ok(resp) => {
                    error!("❌ n8n PENDING respondió con error: {}", resp.status());
                }
                Err(e) => {
                    error!("❌ Error enviando webhook PENDING a n8n: {}", e);
                }
            }
        } else {
            info!("⚠️  n8n PENDING webhook URL no configurada (N8N_ADOPTION_PENDING_URL)");
        }

        Ok(())
    }

    /// Envía notificación a n8n cuando cambia el estado de una adopción (aceptada/rechazada)
    pub async fn notify_adoption_status_to_n8n(
        &self,
        adopcion_data: Value,
        status: &str,
    ) -> Result<()> {
        // Seleccionar la URL correcta según el estado
        let webhook_url = match status {
            "aprobada" => self.n8n_adoption_accepted_url.as_ref(),
            "rechazada" => self.n8n_adoption_rejected_url.as_ref(),
            _ => {
                info!("⚠️  Estado '{}' no requiere notificación a n8n", status);
                return Ok(());
            }
        };

        if let Some(url) = webhook_url {
            info!("📧 Enviando adopción {} a n8n: {}", status.to_uppercase(), url);

            let response = self.client
                .post(url)
                .header("Content-Type", "application/json")
                .json(&adopcion_data)
                .timeout(std::time::Duration::from_secs(10))
                .send()
                .await;

            match response {
                Ok(resp) if resp.status().is_success() => {
                    info!("✅ n8n webhook {} enviado exitosamente", status.to_uppercase());
                }
                Ok(resp) => {
                    error!("❌ n8n {} respondió con error: {}", status.to_uppercase(), resp.status());
                }
                Err(e) => {
                    error!("❌ Error enviando webhook {} a n8n: {}", status.to_uppercase(), e);
                }
            }
        } else {
            let env_var = if status == "aprobada" {
                "N8N_ADOPTION_ACCEPTED_URL"
            } else {
                "N8N_ADOPTION_REJECTED_URL"
            };
            info!("⚠️  n8n {} webhook URL no configurada ({})", status.to_uppercase(), env_var);
        }

        Ok(())
    }

    /// Notifica una adopción al Payments Service para enviar webhooks B2B a partners
    /// 
    /// Este método envía los datos de la adopción al microservicio de pagos,
    /// que se encarga de enviar webhooks firmados con HMAC a todos los partners
    /// suscritos al evento 'adoption.created'.
    /// 
    /// El partner (proyecto de tu compañero) recibirá el email del adoptante
    /// y toda la información de la adopción.
    pub async fn notify_adoption_to_partners(
        &self,
        adoption_id: &str,
        adopter_name: &str,
        adopter_email: &str,
        adopter_phone: Option<&str>,
        adopter_message: Option<&str>,
        animal_id: &str,
        animal_name: &str,
        animal_species: Option<&str>,
        shelter_id: &str,
        shelter_name: Option<&str>,
    ) -> Result<()> {
        if let Some(base_url) = &self.payments_service_url {
            let url = format!("{}/api/adoptions/notify", base_url);
            
            info!("🤝 Enviando adopción a Payments Service para webhooks B2B: {}", url);
            
            let payload = serde_json::json!({
                "adoption_id": adoption_id,
                "status": "pending",
                "adopter": {
                    "name": adopter_name,
                    "email": adopter_email,
                    "phone": adopter_phone,
                    "message": adopter_message
                },
                "animal": {
                    "id": animal_id,
                    "name": animal_name,
                    "species": animal_species
                },
                "shelter": {
                    "id": shelter_id,
                    "name": shelter_name
                }
            });
            
            let response = self.client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&payload)
                .timeout(std::time::Duration::from_secs(10))
                .send()
                .await;
            
            match response {
                Ok(resp) if resp.status().is_success() => {
                    info!("✅ Adopción enviada a Payments Service - webhooks B2B en camino");
                    if let Ok(body) = resp.text().await {
                        info!("📨 Respuesta de Payments Service: {}", body);
                    }
                }
                Ok(resp) => {
                    error!("❌ Payments Service respondió con error: {}", resp.status());
                }
                Err(e) => {
                    error!("❌ Error enviando adopción a Payments Service: {}", e);
                }
            }
        } else {
            info!("⚠️  PAYMENTS_SERVICE_URL no configurada - webhooks B2B deshabilitados");
        }
        
        Ok(())
    }

    /// Notifica cambio de estado de adopción al Payments Service para webhooks B2B
    pub async fn notify_adoption_status_to_partners(
        &self,
        adoption_id: &str,
        status: &str,
        adopter_name: &str,
        adopter_email: &str,
        adopter_phone: Option<&str>,
        animal_id: &str,
        animal_name: &str,
        shelter_id: &str,
    ) -> Result<()> {
        if let Some(base_url) = &self.payments_service_url {
            let url = format!("{}/adoptions/notify/status-change", base_url);
            
            info!("🤝 Enviando cambio de estado a Payments Service: {} -> {}", adoption_id, status);
            
            let payload = serde_json::json!({
                "adoption_id": adoption_id,
                "status": status,
                "adopter": {
                    "name": adopter_name,
                    "email": adopter_email,
                    "phone": adopter_phone
                },
                "animal": {
                    "id": animal_id,
                    "name": animal_name
                },
                "shelter": {
                    "id": shelter_id
                }
            });
            
            let response = self.client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&payload)
                .timeout(std::time::Duration::from_secs(10))
                .send()
                .await;
            
            match response {
                Ok(resp) if resp.status().is_success() => {
                    info!("✅ Cambio de estado enviado a partners B2B");
                }
                Ok(resp) => {
                    error!("❌ Payments Service respondió con error: {}", resp.status());
                }
                Err(e) => {
                    error!("❌ Error enviando cambio de estado: {}", e);
                }
            }
        }
        
        Ok(())
    }
}
