use axum::{extract::State, Json, http::StatusCode, extract::Path};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::refugio_dto::{CreateRefugioDto, UpdateRefugioDto, RefugioResponse};
use domain::models::refugio::{NewRefugio, UpdateRefugio};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

pub fn json_error(status: StatusCode, message: String) -> (StatusCode, Json<ErrorResponse>) {
    (
        status,
        Json(ErrorResponse {
            error: status.to_string(),
            message,
        }),
    )
}

/// Get all refugios
#[utoipa::path(
    get,
    path = "/refugios",
    responses(
        (status = 200, description = "List of refugios successfully retrieved", body = Vec<RefugioResponse>)
    ),
    tag = "refugios"
)]
pub async fn get_refugios(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<RefugioResponse>>, (StatusCode, String)> {
    let refugios = state.refugio_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<RefugioResponse> = refugios.into_iter().map(|r| RefugioResponse {
        id_refugio: r.id_refugio,
        nombre: r.nombre,
        direccion: r.direccion,
        telefono: r.telefono,
        descripcion: r.descripcion,
    }).collect();

    Ok(Json(response))
}

/// Get refugio by ID
#[utoipa::path(
    get,
    path = "/refugios/{id}",
    params(
        ("id" = Uuid, Path, description = "Refugio ID")
    ),
    responses(
        (status = 200, description = "Refugio found successfully", body = RefugioResponse),
        (status = 404, description = "Refugio not found")
    ),
    tag = "refugios"
)]
pub async fn get_refugio_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<RefugioResponse>, (StatusCode, String)> {
    let refugio = state.refugio_service.find_by_id(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    }))
}

/// Create new refugio
#[utoipa::path(
    post,
    path = "/refugios",
    request_body = CreateRefugioDto,
    responses(
        (status = 201, description = "Refugio created successfully", body = RefugioResponse)
    ),
    tag = "refugios"
)]
pub async fn create_refugio(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateRefugioDto>
) -> Result<(StatusCode, Json<RefugioResponse>), (StatusCode, String)> {
    let new_refugio = NewRefugio {
        nombre: payload.nombre,
        direccion: payload.direccion,
        telefono: payload.telefono,
        descripcion: payload.descripcion,
    };

    let refugio = state.refugio_service.create(new_refugio).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    };

    Ok((StatusCode::CREATED, Json(response)))
}
/// Update refugio by ID
#[utoipa::path(
    put,
    path = "/refugios/{id}",
    request_body = UpdateRefugioDto,
    params(
        ("id" = Uuid, Path, description = "Refugio ID")
    ),
    responses(
        (status = 200, description = "Refugio updated successfully", body = RefugioResponse),
        (status = 404, description = "Refugio not found")
    ),
    tag = "refugios"
)]
pub async fn update_refugio(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateRefugioDto>
) -> Result<Json<RefugioResponse>, (StatusCode, String)> {
    let update_refugio = UpdateRefugio {
        nombre: payload.nombre,
        direccion: payload.direccion,
        telefono: Some(payload.telefono),
        descripcion: payload.descripcion,
    };

    let refugio = state.refugio_service.update(id, update_refugio).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = RefugioResponse {
        id_refugio: refugio.id_refugio,
        nombre: refugio.nombre,
        direccion: refugio.direccion,
        telefono: refugio.telefono,
        descripcion: refugio.descripcion,
    };
    Ok(Json(response))
}
/// Delete refugio by ID
#[utoipa::path(
    delete,
    path = "/refugios/{id}",
    params(
        ("id" = Uuid, Path, description = "Refugio ID")
    ),
    responses(
        (status = 204, description = "Refugio deleted successfully"),
        (status = 404, description = "Refugio not found")
    ),
    tag = "refugios"
)]
pub async fn delete_refugio(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.refugio_service.delete(id).await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

// ==================== NUEVAS RUTAS PARA GESTIÓN DE REFUGIOS ====================
// NOTA: Stubs temporales - Requieren DatabaseConnection en AppState para implementación completa

use crate::dto::animal_dto::AnimalResponse;
use crate::dto::adopcion_dto::AdopcionResponse;
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait, Set, ActiveModelTrait};
use entity::entities::{animal, adopcion, prelude::*};

/// GET /refugio/animals-pending - Obtener animales sin refugio
#[utoipa::path(
    get,
    path = "/refugio/animals-pending",
    responses(
        (status = 200, description = "Lista de animales sin refugio", body = Vec<AnimalResponse>),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Gestión de Refugios"
)]
pub async fn get_pending_animals(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<AnimalResponse>>, (StatusCode, Json<ErrorResponse>)> {
    // Buscar animales con estado_adopcion = 'sin_refugio'
    let animales = Animal::find()
        .filter(animal::Column::EstadoAdopcion.eq("sin_refugio"))
        .all(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando animales: {}", e),
        ))?;

    let response: Vec<AnimalResponse> = animales
        .into_iter()
        .map(|a| AnimalResponse {
            id_animal: a.id_animal,
            nombre: a.nombre,
            id_especie: a.id_especie,
            edad: a.edad.and_then(|s| s.parse::<i32>().ok()),
            estado: a.estado,
            descripcion: a.descripcion,
            fotos: a.fotos.map(|s| vec![s]), // Convertir String a Vec<String>
            estado_adopcion: a.estado_adopcion,
            id_refugio: a.id_refugio,
        })
        .collect();

    Ok(Json(response))
}

/// PUT /refugio/adopt-animal/:id - Acoger animal en refugio
#[utoipa::path(
    put,
    path = "/refugio/adopt-animal/{id}",
    params(
        ("id" = Uuid, Path, description = "ID del animal a acoger")
    ),
    responses(
        (status = 200, description = "Animal acogido exitosamente", body = AnimalResponse),
        (status = 404, description = "Animal no encontrado"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Gestión de Refugios"
)]
pub async fn adopt_animal(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<AnimalResponse>, (StatusCode, Json<ErrorResponse>)> {
    // TODO: Extraer id_refugio del usuario autenticado (del JWT)
    // Por ahora, buscar el primer refugio disponible como workaround
    let refugio = entity::entities::prelude::Refugio::find()
        .one(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando refugio: {}", e),
        ))?
        .ok_or_else(|| json_error(
            StatusCode::BAD_REQUEST,
            "No hay refugios disponibles".to_string(),
        ))?;

    // Buscar el animal
    let animal_entity = Animal::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando animal: {}", e),
        ))?
        .ok_or_else(|| json_error(
            StatusCode::NOT_FOUND,
            "Animal no encontrado".to_string(),
        ))?;

    // Actualizar el animal
    let mut animal_active: animal::ActiveModel = animal_entity.into();
    animal_active.id_refugio = Set(Some(refugio.id_refugio));
    animal_active.estado_adopcion = Set(Some("disponible".to_string()));

    let updated_animal = animal_active
        .update(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error actualizando animal: {}", e),
        ))?;

    Ok(Json(AnimalResponse {
        id_animal: updated_animal.id_animal,
        nombre: updated_animal.nombre,
        id_especie: updated_animal.id_especie,
        edad: updated_animal.edad.and_then(|s| s.parse::<i32>().ok()),
        estado: updated_animal.estado,
        descripcion: updated_animal.descripcion,
        fotos: updated_animal.fotos.map(|s| vec![s]),
        estado_adopcion: updated_animal.estado_adopcion,
        id_refugio: updated_animal.id_refugio,
    }))
}

/// GET /refugio/adoption-requests - Obtener solicitudes de adopción pendientes
#[utoipa::path(
    get,
    path = "/refugio/adoption-requests",
    responses(
        (status = 200, description = "Lista de solicitudes de adopción", body = Vec<AdopcionResponse>),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Gestión de Refugios"
)]
pub async fn get_adoption_requests(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<AdopcionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    // TODO: Filtrar por refugio del usuario autenticado
    // Por ahora, retornar todas las adopciones pendientes
    let adopciones = Adopcion::find()
        .filter(adopcion::Column::Estado.eq("pendiente"))
        .all(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando adopciones: {}", e),
        ))?;

    let response: Vec<AdopcionResponse> = adopciones
        .into_iter()
        .filter_map(|a| {
            // Solo incluir adopciones con id_usuario e id_publicacion válidos
            if let (Some(id_usuario), Some(id_publicacion)) = (a.id_usuario, a.id_publicacion) {
                Some(AdopcionResponse {
                    id_adopcion: a.id_adopcion,
                    id_usuario,
                    id_publicacion,
                    fecha_adopcion: a.fecha_adopcion.map(|d| d.to_string()),
                    estado: a.estado,
                    nombre_solicitante: a.nombre_solicitante,
                    email_solicitante: a.email_solicitante,
                    telefono_solicitante: a.telefono_solicitante,
                    direccion_solicitante: a.direccion_solicitante,
                    mensaje: a.mensaje,
                })
            } else {
                None
            }
        })
        .collect();

    Ok(Json(response))
}

/// PUT /refugio/adoption-requests/:id/accept - Aceptar solicitud de adopción
#[utoipa::path(
    put,
    path = "/refugio/adoption-requests/{id}/accept",
    params(
        ("id" = Uuid, Path, description = "ID de la adopción")
    ),
    responses(
        (status = 200, description = "Adopción aceptada", body = AdopcionResponse),
        (status = 404, description = "Adopción no encontrada"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Gestión de Refugios"
)]
pub async fn accept_adoption(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<AdopcionResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Buscar la adopción
    let adopcion_entity = Adopcion::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando adopción: {}", e),
        ))?
        .ok_or_else(|| json_error(
            StatusCode::NOT_FOUND,
            "Adopción no encontrada".to_string(),
        ))?;

    let id_publicacion = adopcion_entity.id_publicacion.ok_or_else(|| json_error(
        StatusCode::BAD_REQUEST,
        "Adopción sin publicación asociada".to_string(),
    ))?;

    // Actualizar estado de la adopción
    let mut adopcion_active: adopcion::ActiveModel = adopcion_entity.clone().into();
    adopcion_active.estado = Set(Some("aprobada".to_string()));

    let updated_adopcion = adopcion_active
        .update(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error actualizando adopción: {}", e),
        ))?;

    // Buscar el animal asociado a través de la publicación
    let publicacion_entity = Publicacion::find_by_id(id_publicacion)
        .one(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando publicación: {}", e),
        ))?;

    if let Some(pub_entity) = publicacion_entity {
        if let Some(id_animal) = pub_entity.id_animal {
            // Actualizar el animal como adoptado
            if let Some(animal_entity) = Animal::find_by_id(id_animal)
                .one(&state.db)
                .await
                .map_err(|e| json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Error buscando animal: {}", e),
                ))?
            {
                let mut animal_active: animal::ActiveModel = animal_entity.into();
                animal_active.estado_adopcion = Set(Some("adoptado".to_string()));
                let _ = animal_active.update(&state.db).await;
            }
        }
    }

    let id_usuario = updated_adopcion.id_usuario.ok_or_else(|| json_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Adopción sin usuario".to_string(),
    ))?;
    let id_publicacion = updated_adopcion.id_publicacion.ok_or_else(|| json_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Adopción sin publicación".to_string(),
    ))?;

    // Enviar notificación a n8n para email de aceptación (no bloqueante)
    let n8n_webhook_client = state.webhook_client.clone();
    let adopcion_for_n8n = updated_adopcion.clone();
    let publicacion_service = state.publicacion_service.clone();
    let animal_service = state.animal_service.clone();
    tokio::spawn(async move {
        // Obtener datos de la publicación para extraer animal y refugio
        let animal_name = "Mascota".to_string();
        let mut animal_id = "".to_string();
        let mut shelter_id = "".to_string();
        
        if let Some(pub_id) = adopcion_for_n8n.id_publicacion {
            if let Ok(Some(publicacion)) = publicacion_service.get(pub_id).await {
                if let Some(animal_uuid) = publicacion.id_animal {
                    animal_id = animal_uuid.to_string();
                    // Obtener el refugio del animal
                    if let Ok(Some(animal)) = animal_service.get(animal_uuid).await {
                        if let Some(shelter_uuid) = animal.id_refugio {
                            shelter_id = shelter_uuid.to_string();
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
                "estado": "aprobada"
            },
            "animal": {
                "name": animal_name,
                "id": animal_id
            },
            "shelter": {
                "id": shelter_id
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        });
        
        let _ = n8n_webhook_client.notify_adoption_status_to_n8n(payload, "aprobada").await;
    });

    Ok(Json(AdopcionResponse {
        id_adopcion: updated_adopcion.id_adopcion,
        id_usuario,
        id_publicacion,
        fecha_adopcion: updated_adopcion.fecha_adopcion.map(|d| d.to_string()),
        estado: updated_adopcion.estado,
        nombre_solicitante: updated_adopcion.nombre_solicitante,
        email_solicitante: updated_adopcion.email_solicitante,
        telefono_solicitante: updated_adopcion.telefono_solicitante,
        direccion_solicitante: updated_adopcion.direccion_solicitante,
        mensaje: updated_adopcion.mensaje,
    }))
}

/// PUT /refugio/adoption-requests/:id/reject - Rechazar solicitud de adopción
#[utoipa::path(
    put,
    path = "/refugio/adoption-requests/{id}/reject",
    params(
        ("id" = Uuid, Path, description = "ID de la adopción")
    ),
    responses(
        (status = 200, description = "Adopción rechazada", body = AdopcionResponse),
        (status = 404, description = "Adopción no encontrada"),
        (status = 500, description = "Error interno del servidor")
    ),
    tag = "Gestión de Refugios"
)]
pub async fn reject_adoption(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<AdopcionResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Buscar la adopción
    let adopcion_entity = Adopcion::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error buscando adopción: {}", e),
        ))?
        .ok_or_else(|| json_error(
            StatusCode::NOT_FOUND,
            "Adopción no encontrada".to_string(),
        ))?;

    // Actualizar estado de la adopción
    let mut adopcion_active: adopcion::ActiveModel = adopcion_entity.into();
    adopcion_active.estado = Set(Some("rechazada".to_string()));

    let updated_adopcion = adopcion_active
        .update(&state.db)
        .await
        .map_err(|e| json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error actualizando adopción: {}", e),
        ))?;

    let id_usuario = updated_adopcion.id_usuario.ok_or_else(|| json_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Adopción sin usuario".to_string(),
    ))?;
    let id_publicacion = updated_adopcion.id_publicacion.ok_or_else(|| json_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Adopción sin publicación".to_string(),
    ))?;

    // Enviar notificación a n8n para email de rechazo (no bloqueante)
    let n8n_webhook_client = state.webhook_client.clone();
    let adopcion_for_n8n = updated_adopcion.clone();
    let publicacion_service = state.publicacion_service.clone();
    let animal_service = state.animal_service.clone();
    tokio::spawn(async move {
        // Obtener datos de la publicación para extraer animal y refugio
        let animal_name = "Mascota".to_string();
        let mut animal_id = "".to_string();
        let mut shelter_id = "".to_string();
        
        if let Some(pub_id) = adopcion_for_n8n.id_publicacion {
            if let Ok(Some(publicacion)) = publicacion_service.get(pub_id).await {
                if let Some(animal_uuid) = publicacion.id_animal {
                    animal_id = animal_uuid.to_string();
                    // Obtener el refugio del animal
                    if let Ok(Some(animal)) = animal_service.get(animal_uuid).await {
                        if let Some(shelter_uuid) = animal.id_refugio {
                            shelter_id = shelter_uuid.to_string();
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
                "estado": "rechazada"
            },
            "animal": {
                "name": animal_name,
                "id": animal_id
            },
            "shelter": {
                "id": shelter_id
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        });
        
        let _ = n8n_webhook_client.notify_adoption_status_to_n8n(payload, "rechazada").await;
    });

    Ok(Json(AdopcionResponse {
        id_adopcion: updated_adopcion.id_adopcion,
        id_usuario,
        id_publicacion,
        fecha_adopcion: updated_adopcion.fecha_adopcion.map(|d| d.to_string()),
        estado: updated_adopcion.estado,
        nombre_solicitante: updated_adopcion.nombre_solicitante,
        email_solicitante: updated_adopcion.email_solicitante,
        telefono_solicitante: updated_adopcion.telefono_solicitante,
        direccion_solicitante: updated_adopcion.direccion_solicitante,
        mensaje: updated_adopcion.mensaje,
    }))
}
