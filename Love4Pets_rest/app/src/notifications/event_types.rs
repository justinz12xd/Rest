use serde::Serialize;

/// Tipos de eventos del WebSocket
#[derive(Debug, Clone, Copy)]
pub enum EventType {
    // Animales
    AnimalCreated,
    AnimalUpdated,
    AnimalDeleted,
    
    // Publicaciones
    PublicacionCreated,
    PublicacionUpdated,
    PublicacionDeleted,
    
    // Adopciones
    AdopcionCreated,
    AdopcionUpdated,
    AdopcionDeleted,
    
    // Refugios
    RefugioCreated,
    RefugioUpdated,
    RefugioDeleted,
    
    // Campañas
    CampaniaCreated,
    CampaniaUpdated,
    CampaniaDeleted,
    
    // Causas Urgentes
    CausaUrgenteCreated,
    CausaUrgenteUpdated,
    CausaUrgenteDeleted,
    
    // Donaciones
    DonacionCreated,
    DonacionUpdated,
    
    // Voluntarios
    VoluntarioCreated,
    VoluntarioUpdated,
    VoluntarioDeleted,
    
    // Seguimientos
    SeguimientoCreated,
    SeguimientoUpdated,
}

impl EventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EventType::AnimalCreated => "animal.created",
            EventType::AnimalUpdated => "animal.updated",
            EventType::AnimalDeleted => "animal.deleted",
            
            EventType::PublicacionCreated => "publicacion.created",
            EventType::PublicacionUpdated => "publicacion.updated",
            EventType::PublicacionDeleted => "publicacion.deleted",
            
            EventType::AdopcionCreated => "adopcion.created",
            EventType::AdopcionUpdated => "adopcion.updated",
            EventType::AdopcionDeleted => "adopcion.deleted",
            
            EventType::RefugioCreated => "refugio.created",
            EventType::RefugioUpdated => "refugio.updated",
            EventType::RefugioDeleted => "refugio.deleted",
            
            EventType::CampaniaCreated => "campania.created",
            EventType::CampaniaUpdated => "campania.updated",
            EventType::CampaniaDeleted => "campania.deleted",
            
            EventType::CausaUrgenteCreated => "causa_urgente.created",
            EventType::CausaUrgenteUpdated => "causa_urgente.updated",
            EventType::CausaUrgenteDeleted => "causa_urgente.deleted",
            
            EventType::DonacionCreated => "donacion.created",
            EventType::DonacionUpdated => "donacion.updated",
            
            EventType::VoluntarioCreated => "voluntario.created",
            EventType::VoluntarioUpdated => "voluntario.updated",
            EventType::VoluntarioDeleted => "voluntario.deleted",
            
            EventType::SeguimientoCreated => "seguimiento.created",
            EventType::SeguimientoUpdated => "seguimiento.updated",
        }
    }
}

/// Estructura genérica para eventos del WebSocket
#[derive(Serialize, Debug)]
pub struct WebSocketEvent<T: Serialize> {
    #[serde(rename = "type")]
    pub event_type: String,
    pub payload: T,
}

impl<T: Serialize> WebSocketEvent<T> {
    pub fn new(event_type: EventType, payload: T) -> Self {
        Self {
            event_type: event_type.as_str().to_string(),
            payload,
        }
    }
}

/// Categorías de recursos para construir las URLs del webhook
#[derive(Debug, Clone, Copy)]
pub enum ResourceCategory {
    Animals,
    Publicaciones,
    Adopciones,
    Refugios,
    Campanias,
    CausasUrgentes,
    Donaciones,
    Voluntarios,
    Seguimientos,
}

impl ResourceCategory {
    pub fn endpoint(&self) -> &'static str {
        match self {
            ResourceCategory::Animals => "animals",
            ResourceCategory::Publicaciones => "publicaciones",
            ResourceCategory::Adopciones => "adopciones",
            ResourceCategory::Refugios => "refugios",
            ResourceCategory::Campanias => "campanias",
            ResourceCategory::CausasUrgentes => "causas_urgentes",
            ResourceCategory::Donaciones => "donaciones",
            ResourceCategory::Voluntarios => "voluntarios",
            ResourceCategory::Seguimientos => "seguimientos",
        }
    }
}
