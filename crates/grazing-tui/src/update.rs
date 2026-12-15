use crate::app::{App, ToastKind};
use crate::overlay::{ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay, Overlay};
use crate::task::{self, UpdateMsg};
use grazing_schema::UpdateStatus;

pub struct UpdateState {
    pub status: UpdateStatus,
    pub installed: Option<String>,
    pub checking: bool,
    pub pending: Option<String>,
}

impl UpdateState {
    pub fn new() -> Self {
        Self {
            status: UpdateStatus {
                current: env!("CARGO_PKG_VERSION").to_string(),
                latest: None,
                available: false,
                url: None,
            },
            installed: None,
            checking: false,
            pending: None,
        }
    }

    pub fn available_version(&self) -> Option<&str> {
        self.status
            .available
            .then_some(self.status.latest.as_deref())
            .flatten()
    }

    pub fn notice(&self) -> Option<(String, bool)> {
        if let Some(version) = &self.installed {
            return Some((format!("✓ updated to v{version} · restart grazing"), true));
        }
        let version = self.available_version()?;
        Some((format!("↑ v{version} available · u upgrade"), false))
    }
}

impl App {
    pub fn request_update(&mut self, manual: bool) {
        if self.update.checking {
            if manual {
                self.toast(ToastKind::Info, "checking for updates");
            }
            return;
        }
        self.update.checking = true;
        if manual {
            self.toast(ToastKind::Info, "checking for updates");
        }
        self.dirty = true;
        task::load_update(self.tx.clone(), self.client.clone(), manual);
    }

    pub fn apply_update(&mut self, message: UpdateMsg) {
        match message {
            UpdateMsg::Loaded { status, manual } => {
                self.update.checking = false;
                self.record_update(status, manual);
                if manual && !self.update.status.available {
                    let message = self
                        .update
                        .status
                        .latest
                        .as_deref()
                        .map(|latest| format!("grazing v{latest} is up to date"))
                        .unwrap_or_else(|| "grazing is up to date".to_string());
                    self.toast(ToastKind::Success, message);
                }
            }
            UpdateMsg::Failed { error, manual } => {
                self.update.checking = false;
                if manual {
                    self.toast(ToastKind::Error, format!("update check failed: {error}"));
                }
            }
            UpdateMsg::Available(status) => {
                self.update.checking = false;
                self.record_update(status, false);
            }
        }
        self.dirty = true;
    }

    fn record_update(&mut self, status: UpdateStatus, manual: bool) {
        let previous_available = self.update.status.available;
        let previous_latest = self.update.status.latest.clone();
        let available = status.available;
        let latest = status.latest.clone();
        self.update.status = status;
        let Some(latest) = latest.filter(|_| available) else {
            return;
        };
        if self.update.installed.as_deref() == Some(latest.as_str()) {
            return;
        }
        if manual || !previous_available || previous_latest.as_deref() != Some(latest.as_str()) {
            self.toast(
                ToastKind::Info,
                format!("update v{latest} available · press u"),
            );
        }
    }

    pub fn open_upgrade(&mut self) {
        if let Some(version) = &self.update.installed {
            self.toast(
                ToastKind::Info,
                format!("restart grazing to use v{version}"),
            );
            return;
        }
        let Some(version) = self.update.available_version().map(str::to_string) else {
            self.request_update(true);
            return;
        };
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: "upgrade grazing".to_string(),
            lines: vec![
                ConfirmLine {
                    text: format!("v{} -> v{version}", self.update.status.current),
                    kind: ConfirmLineKind::Text,
                },
                ConfirmLine {
                    text: "download from GitHub Releases and verify the checksum".to_string(),
                    kind: ConfirmLineKind::Muted,
                },
                ConfirmLine {
                    text: "running core jobs must finish before upgrading".to_string(),
                    kind: ConfirmLineKind::Warning,
                },
            ],
            action: ConfirmAction::Upgrade { version },
            danger: false,
            force: false,
            keep_branches: false,
            autostash: false,
            toggles: false,
            sync_toggle: false,
        }));
        self.dirty = true;
    }

    pub fn start_upgrade(&mut self, version: String) {
        let title = format!("upgrade grazing to v{version}");
        if self.launch(title, vec!["upgrade".to_string()], None) {
            self.update.pending = Some(version);
        }
    }

    pub fn upgrade_finished(&mut self, ok: bool) {
        let Some(version) = self.update.pending.take() else {
            return;
        };
        if ok {
            self.update.installed = Some(version.clone());
            self.update.status.available = false;
            self.toast(
                ToastKind::Success,
                format!("updated to v{version} · restart grazing"),
            );
        }
    }

    pub fn cancel_upgrade(&mut self) {
        self.update.pending = None;
    }
}
