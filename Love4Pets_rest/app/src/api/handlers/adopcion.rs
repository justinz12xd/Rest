use axum::{extract::{State, Path}, Json, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::adopcion_dto::{CreateAdopcionDto, UpdateAdopcionDto, AdopcionResponse};
use domain::models::adopcion::{NewAdopcion, UpdateAdopcion};


/// Get all adopciones
#[utoipa::path(
    get,
    path = "/adopciones",
    responses(
        (status = 200, description = "List of adopciones successfully retrieved", body = Vec<AdopcionResponse>)
    ),
    tag = "adopciones"
)]
pub async fn list_adopciones(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<AdopcionResponse>>, (StatusCode, String)> {
    let adopciones = state.adopcion_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<AdopcionResponse> = adopciones.into_iter().map(|a| AdopcionResponse {
        id_adopcion: a.id_adopcion,
        fecha_adopcion: a.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: a.estado,
        id_publicacion: a.id_publicacion,
        id_usuario: a.id_usuario,
        nombre_solicitante: a.nombre_solicitante,
        email_solicitante: a.email_solicitante,
        telefono_solicitante: a.telefono_solicitante,
        direccion_solicitante: a.direccion_solicitante,
        mensaje: a.mensaje,
    }).collect();
    
    Ok(Json(response))
}

/// Get adopcion by ID
#[utoipa::path(
    get,
    path = "/adopciones/{id}",
    responses(
        (status = 200, description = "Adopcion found successfully", body = AdopcionResponse),
        (status = 404, description = "Adopcion not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Adopcion database id")
    ),
    tag = "adopciones"
)]
pub async fn get_adopcion_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    let adopcion = state.adopcion_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = AdopcionResponse {
        id_adopcion: adopcion.id_adopcion,
        fecha_adopcion: adopcion.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: adopcion.estado,
        id_publicacion: adopcion.id_publicacion,
        id_usuario: adopcion.id_usuario,
        nombre_solicitante: adopcion.nombre_solicitante,
        email_solicitante: adopcion.email_solicitante,
        telefono_solicitante: adopcion.telefono_solicitante,
        direccion_solicitante: adopcion.direccion_solicitante,
        mensaje: adopcion.mensaje,
    };

    Ok(Json(response))
}

/// Create new adopcion  
#[utoipa::path(
    post,
    path = "/adopciones",
    request_body = CreateAdopcionDto,
    responses(
        (status = 201, description = "Adopcion created successfully", body = AdopcionResponse)
    ),
    tag = "adopciones"
)]
pub async fn create_adopcion(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateAdopcionDto>
) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    use chrono::{DateTime, Utc};
    
    let fecha_adopcion = if let Some(fecha_str) = payload.fecha_adopcion {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid date format: {}", e)))?
            .with_timezone(&Utc))
    } else {
        None
    };
    
    // Resolver id_publicacion: si viene directamente úsalo, si no intenta buscar por id_animal
    let id_publicacion = if let Some(pub_id) = payload.id_publicacion {
        Some(pub_id)
    } else if let Some(animal_id) = payload.id_animal {
        // Buscar publicación activa para este animal
        match state.publicacion_service.list().await {
            Ok(pubs) => pubs.iter()
                .find(|p| p.id_animal == Some(animal_id) && p.estado.as_deref() == Some("activa"))
                .map(|p| p.id_publicacion),
            Err(_) => None
        }
    } else {
        None
    };
    
    let new_adopcion = NewAdopcion {
        fecha_adopcion,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_publicacion,
        nombre_solicitante: payload.nombre_solicitante,
        email_solicitante: payload.email_solicitante,
        telefono_solicitante: payload.telefono_solicitante,
        direccion_solicitante: payload.direccion_solicitante,
        mensaje: payload.mensaje,
    };

    let adopcion = state.adopcion_service.create(new_adopcion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // ✅ ACTUALIZAR ESTADO DEL ANIMAL A "en_proceso" cuando se crea la adopción
    // Obtener el id_animal de la publicación o directamente del payload
    let animal_id_to_update = if let Some(animal_id) = payload.id_animal {
        Some(animal_id)
    } else if let Some(pub_id) = adopcion.id_publicacion {
        // Obtener id_animal desde la publicación
        match state.publicacion_service.get(pub_id).await {
            Ok(Some(publicacion)) => publicacion.id_animal,
            _ => None
        }
    } else {
        None
    };

    // Actualizar el estado del animal si se encontró el ID
    if let Some(animal_id) = animal_id_to_update {
        use domain::models::animal::UpdateAnimal;
        
        let update_animal = UpdateAnimal {
            nombre: None,
            id_especie: None,
            edad: None,
            estado: None,
            descripcion: None,
            fotos: None,
            estado_adopcion: Some("en_proceso".to_string()), // ⭐ Cambiar a "en_proceso"
            id_refugio: None,
        };
        
        match state.animal_service.update(animal_id, update_animal).await {
            Ok(_) => {
                tracing::info!("✅ Animal {} marcado como 'en_proceso' tras crear adopción", animal_id);
            }
            Err(e) => {
                tracing::error!("❌ Error al actualizar estado del animal {}: {}", animal_id, e);
            }
        }
    }

    // Enviar notificación webhook al servicio WebSocket (no bloqueante)
    let webhook_client = state.webhook_client.clone();
    let adopcion_clone = adopcion.clone();
    tokio::spawn(async move {
        let _ = webhook_client.notify_adoption_created(
            &adopcion_clone.id_adopcion.to_string(),
            "Usuario", // Aquí podrías obtener el nombre del usuario si lo necesitas
            &adopcion_clone.id_publicacion.unwrap_or_default().to_string(),
        ).await;
    });

    // Enviar notificación completa a n8n para automatización de emails (no bloqueante)
    let n8n_webhook_client = state.webhook_client.clone();
    let adopcion_for_n8n = adopcion.clone();
    let publicacion_service = state.publicacion_service.clone();
    let animal_service = state.animal_service.clone();
    let refugio_service = state.refugio_service.clone();
    tokio::spawn(async move {
        // Obtener datos de la publicación para extraer animal y refugio
        let mut animal_name = "Mascota".to_string();
        let mut animal_id = "".to_string();
        let mut animal_species: Option<String> = None;
        let mut shelter_id = "".to_string();
        let mut shelter_name: Option<String> = None;
        
        if let Some(pub_id) = adopcion_for_n8n.id_publicacion {
            if let Ok(Some(publicacion)) = publicacion_service.get(pub_id).await {
                if let Some(animal_uuid) = publicacion.id_animal {
                    animal_id = animal_uuid.to_string();
                    // Obtener el nombre y refugio del animal
                    if let Ok(Some(animal)) = animal_service.get(animal_uuid).await {
                        // Obtener el nombre del animal
                        animal_name = animal.nombre.clone();
                        // Obtener el refugio del animal
                        if let Some(shelter_uuid) = animal.id_refugio {
                            shelter_id = shelter_uuid.to_string();
                            // Obtener nombre del refugio
                            if let Ok(refugio) = refugio_service.find_by_id(shelter_uuid).await {
                                shelter_name = Some(refugio.nombre.clone());
                            }
                        }
                    }
                }
            }
        }
        
        let payload = serde_json::json!({
            "adopter": {
                "name": adopcion_for_n8n.nombre_solicitante.clone().unwrap_or_else(|| "Usuario".to_string()),
                "email": adopcion_for_n8n.email_solicitante.clone().unwrap_or_default(),
                "phone": adopcion_for_n8n.telefono_solicitante.clone().unwrap_or_default(),
                "message": adopcion_for_n8n.mensaje.clone().unwrap_or_default()
            },
            "adoption": {
                "id": adopcion_for_n8n.id_adopcion.to_string(),
                "estado": adopcion_for_n8n.estado.clone().unwrap_or_else(|| "pendiente".to_string())
            },
            "animal": {
                "name": animal_name.clone(),
                "id": animal_id.clone()
            },
            "shelter": {
                "id": shelter_id.clone()
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        });
        
        let _ = n8n_webhook_client.notify_adoption_to_n8n(payload).await;
        
        // === NUEVO: Notificar a partners B2B via Payments Service ===
        let adopter_name = adopcion_for_n8n.nombre_solicitante.clone().unwrap_or_else(|| "Usuario".to_string());
        let adopter_email = adopcion_for_n8n.email_solicitante.clone().unwrap_or_default();
        let adopter_phone = adopcion_for_n8n.telefono_solicitante.clone();
        let adopter_message = adopcion_for_n8n.mensaje.clone();
        
        let _ = n8n_webhook_client.notify_adoption_to_partners(
            &adopcion_for_n8n.id_adopcion.to_string(),
            &adopter_name,
            &adopter_email,
            adopter_phone.as_deref(),
            adopter_message.as_deref(),
            &animal_id,
            &animal_name,
            animal_species.as_deref(),
            &shelter_id,
            shelter_name.as_deref(),
        ).await;
    });

    let response = AdopcionResponse {
        id_adopcion: adopcion.id_adopcion,
        fecha_adopcion: adopcion.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: adopcion.estado,
        id_publicacion: adopcion.id_publicacion,
        id_usuario: adopcion.id_usuario,
        nombre_solicitante: adopcion.nombre_solicitante,
        email_solicitante: adopcion.email_solicitante,
        telefono_solicitante: adopcion.telefono_solicitante,
        direccion_solicitante: adopcion.direccion_solicitante,
        mensaje: adopcion.mensaje,
    };

    Ok(Json(response))
}

/// Update adopcion by ID
#[utoipa::path(
    put,
    path = "/adopciones/{id}",
    request_body = UpdateAdopcionDto,
    responses(
        (status = 200, description = "Adopcion updated successfully", body = AdopcionResponse),
        (status = 404, description = "Adopcion not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Adopcion database id")
    ),
    tag = "adopciones"
)]
pub async fn update_adopcion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateAdopcionDto>
) -> Result<Json<AdopcionResponse>, (StatusCode, String)> {
    use chrono::{DateTime, Utc};
    
    let fecha_adopcion = if let Some(fecha_str) = payload.fecha_adopcion {
        Some(DateTime::parse_from_rfc3339(&fecha_str)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid date format: {}", e)))?
            .with_timezone(&Utc))
    } else {
        None
    };
    
    let update_adopcion = UpdateAdopcion {
        fecha_adopcion,
        estado: payload.estado,
        id_usuario: payload.id_usuario,
        id_publicacion: payload.id_publicacion,
        nombre_solicitante: payload.nombre_solicitante,
        email_solicitante: payload.email_solicitante,
        telefono_solicitante: payload.telefono_solicitante,
        direccion_solicitante: payload.direccion_solicitante,
        mensaje: payload.mensaje,
    };

    let adopcion = state.adopcion_service.update(id, update_adopcion).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = AdopcionResponse {
        id_adopcion: adopcion.id_adopcion,
        fecha_adopcion: adopcion.fecha_adopcion.map(|dt| dt.to_rfc3339()),
        estado: adopcion.estado,
        id_publicacion: adopcion.id_publicacion,
        id_usuario: adopcion.id_usuario,
        nombre_solicitante: adopcion.nombre_solicitante,
        email_solicitante: adopcion.email_solicitante,
        telefono_solicitante: adopcion.telefono_solicitante,
        direccion_solicitante: adopcion.direccion_solicitante,
        mensaje: adopcion.mensaje,
    };

    Ok(Json(response))
}

/// Delete adopcion by ID
#[utoipa::path(
    delete,
    path = "/adopciones/{id}",
    responses(
        (status = 204, description = "Adopcion deleted successfully"),
        (status = 404, description = "Adopcion not found")
    ),
    params(
        ("id" = Uuid, Path, description = "Adopcion database id")
    ),
    tag = "adopciones"
)]
pub async fn delete_adopcion(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.adopcion_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
