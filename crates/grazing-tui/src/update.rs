use crate::app::{App, ToastKind};
use crate::i18n::{self, Language};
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

    pub fn notice(&self, lang: Language) -> Option<(String, bool)> {
        if let Some(version) = &self.installed {
            return Some((
                i18n::tr(
                    lang,
                    "✓ Updated to v{version} · restart grazing",
                    &[("version", version)],
                ),
                true,
            ));
        }
        let version = self.available_version()?;
        Some((
            i18n::tr(
                lang,
                "↑ v{version} available · u Upgrade",
                &[("version", version)],
            ),
            false,
        ))
    }
}

impl App {
    pub fn request_update(&mut self, manual: bool) {
        if self.update.checking {
            if manual {
                self.toast(ToastKind::Info, self.t("Checking for updates"));
            }
            return;
        }
        self.update.checking = true;
        if manual {
            self.toast(ToastKind::Info, self.t("Checking for updates"));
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
                        .map(|latest| {
                            self.tr("grazing v{latest} is up to date", &[("latest", latest)])
                        })
                        .unwrap_or_else(|| self.t("grazing is up to date").to_string());
                    self.toast(ToastKind::Success, message);
                }
            }
            UpdateMsg::Failed { error, manual } => {
                self.update.checking = false;
                if manual {
                    let text = self.tr("Update check failed: {error}", &[("error", &error)]);
                    self.toast(ToastKind::Error, text);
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
            let text = self.tr(
                "Update v{latest} available · press u",
                &[("latest", &latest)],
            );
            self.toast(ToastKind::Info, text);
        }
    }

    pub fn open_upgrade(&mut self) {
        if let Some(version) = &self.update.installed {
            let text = self.tr("Restart grazing to use v{version}", &[("version", version)]);
            self.toast(ToastKind::Info, text);
            return;
        }
        let Some(version) = self.update.available_version().map(str::to_string) else {
            self.request_update(true);
            return;
        };
        let current = self.update.status.current.clone();
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: self.t("Upgrade grazing").to_string(),
            lines: vec![
                ConfirmLine {
                    text: format!("v{current} -> v{version}"),
                    kind: ConfirmLineKind::Text,
                },
                ConfirmLine {
                    text: self
                        .t("Download from GitHub Releases and verify the checksum")
                        .to_string(),
                    kind: ConfirmLineKind::Muted,
                },
                ConfirmLine {
                    text: self
                        .t("Running core jobs must finish before upgrading")
                        .to_string(),
                    kind: ConfirmLineKind::Warning,
                },
            ],
            action: ConfirmAction::Upgrade { version },
            danger: false,
            force: false,
            force_branch: false,
            keep_branches: false,
            toggles: false,
            scroll: 0,
            plan: None,
            plan_loading: false,
            plan_error: None,
            plan_token: 0,
            confirm_pending: false,
        }));
        self.dirty = true;
    }

    pub fn start_upgrade(&mut self, version: String) {
        let title = self.tr("Upgrade grazing to v{version}", &[("version", &version)]);
        if self.launch(title, None, vec!["upgrade".to_string()], None) {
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
            let text = self.tr(
                "Updated to v{version} · restart grazing",
                &[("version", &version)],
            );
            self.toast(ToastKind::Success, text);
        }
    }

    pub fn cancel_upgrade(&mut self) {
        self.update.pending = None;
    }
}
