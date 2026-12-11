use serde::Serialize;
use std::sync::Arc;
use tokio::sync::broadcast;

#[derive(Clone, Debug)]
pub struct EventFrame {
    pub name: String,
    pub data: Arc<str>,
}

#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<Arc<EventFrame>>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    pub fn publish<T>(&self, name: &str, data: &T)
    where
        T: Serialize + ?Sized,
    {
        let Ok(data) = serde_json::to_string(data) else {
            return;
        };
        let _ = self.sender.send(Arc::new(EventFrame {
            name: name.to_string(),
            data: Arc::from(data),
        }));
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<EventFrame>> {
        self.sender.subscribe()
    }
}
