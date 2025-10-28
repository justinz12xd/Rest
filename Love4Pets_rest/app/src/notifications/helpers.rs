/// Macros y helpers para simplificar la integración de notificaciones WebSocket
/// 
/// Estos helpers encapsulan el patrón de notificación en background para
/// reducir el boilerplate en los handlers.

use std::sync::Arc;
use crate::state::AppState;
use crate::notifications::WebSocketNotifier;
use serde::Serialize;
use uuid::Uuid;

/// Helper para enviar notificaciones de creación en background
pub fn notify_created<T: Serialize + Send + 'static>(
    notifier: Arc<WebSocketNotifier>,
    data: T,
    notify_fn: fn(&WebSocketNotifier, &T) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
) {
    tokio::spawn(async move {
        notify_fn(&notifier, &data).await;
    });
}

/// Helper para enviar notificaciones de actualización en background
pub fn notify_updated<T: Serialize + Send + 'static>(
    notifier: Arc<WebSocketNotifier>,
    data: T,
    notify_fn: fn(&WebSocketNotifier, &T) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
) {
    tokio::spawn(async move {
        notify_fn(&notifier, &data).await;
    });
}

/// Helper para enviar notificaciones de eliminación en background
pub fn notify_deleted(
    notifier: Arc<WebSocketNotifier>,
    id: Uuid,
    notify_fn: fn(&WebSocketNotifier, Uuid) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>
) {
    tokio::spawn(async move {
        notify_fn(&notifier, id).await;
    });
}

/// Trait helper para hacer más fácil la notificación desde los handlers
pub trait NotificationHelper {
    fn notify_in_background<F, Fut>(&self, f: F)
    where
        F: FnOnce(Arc<WebSocketNotifier>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = ()> + Send + 'static;
}

impl NotificationHelper for Arc<AppState> {
    fn notify_in_background<F, Fut>(&self, f: F)
    where
        F: FnOnce(Arc<WebSocketNotifier>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        let notifier = self.websocket_notifier.clone();
        tokio::spawn(async move {
            f(notifier).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_helper_compiles() {
        // Este test solo verifica que el código compile correctamente
        // Los tests reales requerirían un AppState mockado
    }
}
