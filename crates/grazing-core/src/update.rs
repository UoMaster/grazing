use crate::cli::Cli;
use crate::error::CoreError;
use crate::events::EventBus;
use grazing_protocol::event;
use grazing_schema::UpdateStatus;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(600);

#[derive(Clone)]
pub struct UpdateManager {
    cli: Cli,
    events: EventBus,
    current: String,
    status: Arc<Mutex<Option<UpdateStatus>>>,
    gate: Arc<tokio::sync::Mutex<()>>,
}

impl UpdateManager {
    pub fn new(cli: Cli, events: EventBus, current: String) -> Self {
        Self {
            cli,
            events,
            current,
            status: Arc::new(Mutex::new(None)),
            gate: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    pub fn status(&self) -> UpdateStatus {
        self.status
            .lock()
            .ok()
            .and_then(|status| status.clone())
            .unwrap_or_else(|| UpdateStatus {
                current: self.current.clone(),
                latest: None,
                available: false,
                url: None,
            })
    }

    pub async fn check(&self) -> Result<UpdateStatus, CoreError> {
        let _guard = self.gate.lock().await;
        let value = self
            .cli
            .json(["api", "update-check"])
            .await
            .map_err(CoreError::from)?;
        let status: UpdateStatus = serde_json::from_value(value).map_err(CoreError::internal)?;
        let previous = self.status();
        {
            let mut stored = self.status.lock().unwrap();
            *stored = Some(status.clone());
        }
        let changed = !previous.available || previous.latest != status.latest;
        if status.available && changed {
            self.events.publish(event::UPDATE_AVAILABLE, &status);
        }
        Ok(status)
    }

    pub async fn run(self) {
        if disabled() {
            return;
        }
        loop {
            let _ = self.check().await;
            tokio::time::sleep(INTERVAL).await;
        }
    }
}

fn disabled() -> bool {
    std::env::var("GRAZING_DISABLE_UPDATE_CHECK")
        .ok()
        .is_some_and(|value| matches!(value.to_ascii_lowercase().as_str(), "1" | "true"))
}
