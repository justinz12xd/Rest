use axum::{extract::{State, Path}, Json, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;
use crate::state::AppState;
use crate::dto::animal_dto::{CreateAnimalDto, UpdateAnimalDto, AnimalResponse};
use domain::models::animal::{NewAnimal, UpdateAnimal};

/// Get all animals
#[utoipa::path(
    get,
    path = "/animals",
    responses(
        (status = 200, description = "List of animals successfully retrieved", body = Vec<AnimalResponse>)
    ),
    tag = "animales"
)]
pub async fn get_animals(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<AnimalResponse>>, (StatusCode, String)> {
    let animals = state.animal_service.list().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    let response: Vec<AnimalResponse> = animals.into_iter().map(|a| AnimalResponse {
        id_animal: a.id_animal,
        nombre: a.nombre,
        id_especie: a.id_especie,
        edad: a.edad,
        estado: a.estado,
        descripcion: a.descripcion,
        fotos: a.fotos,
        estado_adopcion: a.estado_adopcion,
        id_refugio: a.id_refugio,
    }).collect();
    
    Ok(Json(response))
}

/// Get animal by ID
#[utoipa::path(
    get,
    path = "/animals/{id}",
    params(
        ("id" = Uuid, Path, description = "Animal ID")
    ),
    responses(
        (status = 200, description = "Animal found successfully", body = AnimalResponse),
        (status = 404, description = "Animal not found")
    ),
    tag = "animales"
)]
pub async fn get_animal_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<AnimalResponse>, (StatusCode, String)> {
    let animal = state.animal_service.get(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    match animal {
        Some(a) => Ok(Json(AnimalResponse {
            id_animal: a.id_animal,
            nombre: a.nombre,
            id_especie: a.id_especie,
            edad: a.edad,
            estado: a.estado,
            descripcion: a.descripcion,
            fotos: a.fotos,
            estado_adopcion: a.estado_adopcion,
            id_refugio: a.id_refugio,
        })),
        None => Err((StatusCode::NOT_FOUND, "Animal not found".to_string()))
    }
}

/// Create new animal
#[utoipa::path(
    post,
    path = "/animals",
    request_body = CreateAnimalDto,
    responses(
        (status = 201, description = "Animal created successfully", body = AnimalResponse),
        (status = 400, description = "Invalid input")
    ),
    tag = "animales",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create_animal(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateAnimalDto>
) -> Result<(StatusCode, Json<AnimalResponse>), (StatusCode, String)> {
    // Debug logging to see what data we're receiving
    println!("🐕 Creating animal with payload:");
    println!("  - nombre: {}", payload.nombre);
    println!("  - fotos: {:?}", payload.fotos);
    println!("  - id_especie: {:?}", payload.id_especie);
    println!("  - estado: {:?}", payload.estado);
    
    let new_animal = NewAnimal {
        nombre: payload.nombre,
        id_especie: payload.id_especie,
        edad: payload.edad,
        estado: payload.estado,
        descripcion: payload.descripcion,
        fotos: payload.fotos.clone(),
        estado_adopcion: payload.estado_adopcion,
        id_refugio: payload.id_refugio,
    };
    
    println!("🐕 NewAnimal struct fotos: {:?}", new_animal.fotos);
    
    let created = state.animal_service.create(new_animal).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // 🔔 Enviar notificación WebSocket en background
    let response = AnimalResponse {
        id_animal: created.id_animal,
        nombre: created.nombre.clone(),
        id_especie: created.id_especie,
        edad: created.edad,
        estado: created.estado.clone(),
        descripcion: created.descripcion.clone(),
        fotos: created.fotos.clone(),
        estado_adopcion: created.estado_adopcion.clone(),
        id_refugio: created.id_refugio,
    };
    
    let notifier = state.websocket_notifier.clone();
    let response_clone = response.clone();
    tokio::spawn(async move {
        notifier.notify_animal_created(&response_clone).await;
    });
    
    Ok((StatusCode::CREATED, Json(response)))
}

/// Update animal
#[utoipa::path(
    put,
    path = "/animals/{id}",
    params(
        ("id" = Uuid, Path, description = "Animal ID")
    ),
    request_body = UpdateAnimalDto,
    responses(
        (status = 200, description = "Animal updated successfully", body = AnimalResponse),
        (status = 404, description = "Animal not found"),
        (status = 400, description = "Invalid input")
    ),
    tag = "animales",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_animal(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateAnimalDto>
) -> Result<Json<AnimalResponse>, (StatusCode, String)> {
    let update = UpdateAnimal {
        nombre: payload.nombre,
        id_especie: payload.id_especie,
        edad: payload.edad,
        estado: payload.estado,
        descripcion: payload.descripcion,
        fotos: payload.fotos,
        estado_adopcion: payload.estado_adopcion,
        id_refugio: payload.id_refugio,
    };
    
    let updated = state.animal_service.update(id, update).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // 🔔 Enviar notificación WebSocket en background
    let response = AnimalResponse {
        id_animal: updated.id_animal,
        nombre: updated.nombre.clone(),
        id_especie: updated.id_especie,
        edad: updated.edad,
        estado: updated.estado.clone(),
        descripcion: updated.descripcion.clone(),
        fotos: updated.fotos.clone(),
        estado_adopcion: updated.estado_adopcion.clone(),
        id_refugio: updated.id_refugio,
    };
    
    let notifier = state.websocket_notifier.clone();
    let response_clone = response.clone();
    tokio::spawn(async move {
        notifier.notify_animal_updated(&response_clone).await;
    });
    
    Ok(Json(response))
}

/// Delete animal
#[utoipa::path(
    delete,
    path = "/animals/{id}",
    params(
        ("id" = Uuid, Path, description = "Animal ID")
    ),
    responses(
        (status = 204, description = "Animal deleted successfully"),
        (status = 404, description = "Animal not found")
    ),
    tag = "animales",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_animal(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, (StatusCode, String)> {
    state.animal_service.delete(id).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // 🔔 Enviar notificación WebSocket en background
    let notifier = state.websocket_notifier.clone();
    tokio::spawn(async move {
        notifier.notify_animal_deleted(id).await;
    });
    
    Ok(StatusCode::NO_CONTENT)
}
