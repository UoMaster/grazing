use crate::app::{App, Focus, LogKind, ToastKind, View};
use crate::overlay::Overlay;
use crate::task::{self, LineLevel, Msg};
use std::time::{Duration, Instant};
impl App {
    pub fn handle(&mut self, message: Msg) {
        self.dirty = true;
        match message {
            Msg::RuntimeLoaded(_)
            | Msg::RuntimeFailed(_)
            | Msg::RuntimeLogsLoaded { .. }
            | Msg::RuntimeLogsFailed { .. }
            | Msg::RuntimeUpdated(_)
            | Msg::RuntimeLog(_)
            | Msg::RuntimeActivateAccepted { .. }
            | Msg::RuntimeActivateFailed { .. }
            | Msg::RuntimeStopAccepted { .. }
            | Msg::RuntimeStopFailed { .. } => self.on_runtime(message),
            Msg::ListLoaded {
                workspaces,
                warnings,
            } => {
                self.list_loading = false;
                self.last_list = Instant::now();
                self.workspaces = workspaces;
                if self.disk_ready && self.usage.disk.workspaces.len() != self.workspaces.len() {
                    self.request_disk(true);
                }
                let known = self
                    .workspaces
                    .iter()
                    .map(|workspace| workspace.id.clone())
                    .collect::<Vec<_>>();
                self.snapshots
                    .retain(|id, _| known.iter().any(|known| known == id));
                self.snapshot_errors
                    .retain(|id, _| known.iter().any(|known| known == id));
                self.snapshot_loading
                    .retain(|id| known.iter().any(|known| known == id));
                self.snapshot_pending
                    .retain(|id| known.iter().any(|known| known == id));
                let pending = self.pending_select_ref.take();
                if let Some(reference) = pending {
                    if let Some(found) = self
                        .workspaces
                        .iter()
                        .find(|workspace| workspace.reference == reference)
                        .map(|workspace| workspace.id.clone())
                    {
                        self.selected = Some(found.clone());
                        self.project = self
                            .workspace_by_id(&found)
                            .and_then(|workspace| workspace.projects.first())
                            .map(|project| project.name.clone());
                        self.changes.reset_workspace();
                        self.view = View::Overview;
                        self.focus = Focus::Main;
                    } else if !self.workspaces.is_empty() {
                        self.pending_select_ref = Some(reference);
                    }
                }
                let handoff = self
                    .pending_handoff
                    .as_ref()
                    .filter(|_| !self.activity.running())
                    .and_then(|reference| {
                        self.workspaces
                            .iter()
                            .find(|workspace| &workspace.reference == reference)
                            .cloned()
                    });
                if let Some(details) = handoff {
                    self.pending_handoff = None;
                    self.open_agents(&details);
                }
                if self
                    .selected
                    .as_ref()
                    .is_none_or(|selected| !known.contains(selected))
                {
                    self.selected = self
                        .workspaces
                        .first()
                        .map(|workspace| workspace.id.clone());
                    self.project = None;
                }
                if let Some(project) = &self.changes.project
                    && self.selected_details().is_some_and(|workspace| {
                        !workspace
                            .projects
                            .iter()
                            .any(|entry| &entry.name == project)
                    })
                {
                    self.changes.project = None;
                }
                self.ensure_project();
                if !warnings.is_empty() {
                    for warning in &warnings {
                        self.activity.push(LogKind::Error, warning);
                    }
                    self.toast(ToastKind::Error, warnings[0].clone());
                }
                let changed_projects = self.selected_snapshot().is_some_and(|snapshot| {
                    let current = self
                        .selected_details()
                        .map(|workspace| {
                            workspace
                                .projects
                                .iter()
                                .map(|project| project.name.clone())
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();
                    let known = snapshot
                        .projects
                        .iter()
                        .map(|project| project.name.clone())
                        .collect::<Vec<_>>();
                    current != known
                });
                self.request_snapshot(changed_projects);
                if self.view == View::Changes {
                    if self.changes.snapshot.is_none() {
                        self.request_diff(false);
                    } else {
                        self.changes.rebuild();
                        self.changes.prepare_patch();
                    }
                }
            }
            Msg::ListFailed(error) => {
                self.list_loading = false;
                self.toast(ToastKind::Error, error.clone());
                self.activity.push(LogKind::Error, &error);
            }
            Msg::StatsLoaded { runtime, memory } => {
                let elapsed = self.stats_at.elapsed().as_millis().max(1) as u64;
                if self.stats_ready {
                    let delta = runtime.cpu_ms.saturating_sub(self.usage.runtime.cpu_ms);
                    let percent = delta as f32 * 100.0 / elapsed as f32;
                    self.stats_cpu = Some(percent.min(999.0));
                }
                self.usage.runtime = runtime;
                self.usage.memory = memory;
                self.stats_ready = true;
                self.stats_loading = false;
                self.stats_at = Instant::now();
            }
            Msg::DiskLoaded { disk } => {
                self.usage.disk = disk;
                self.disk_ready = true;
                self.disk_loading = false;
            }
            Msg::SnapshotLoaded {
                workspace,
                snapshot,
            } => {
                self.snapshot_loading.remove(&workspace);
                let pending = self.snapshot_pending.remove(&workspace);
                self.snapshot_errors.remove(&workspace);
                let selected = self.selected.as_deref() == Some(workspace.as_str());
                self.snapshots.insert(workspace, snapshot);
                if selected {
                    self.ensure_project();
                }
                if pending {
                    self.request_snapshot(true);
                }
            }
            Msg::SnapshotFailed { workspace, error } => {
                self.snapshot_loading.remove(&workspace);
                let pending = self.snapshot_pending.remove(&workspace);
                self.snapshot_errors.insert(workspace, error);
                if pending {
                    self.request_snapshot(true);
                }
            }
            Msg::DiffLoaded {
                request,
                workspace,
                mode,
                snapshot,
            } => {
                if request != self.changes.request
                    || self.selected.as_deref() != Some(workspace.as_str())
                    || mode != self.changes.mode
                {
                    return;
                }
                self.changes.loading = false;
                self.changes.error = None;
                self.changes.snapshot = Some(snapshot);
                self.changes.rebuild();
                self.changes.prepare_patch();
            }
            Msg::DiffFailed {
                request,
                workspace,
                error,
            } => {
                if request != self.changes.request
                    || self.selected.as_deref() != Some(workspace.as_str())
                {
                    return;
                }
                self.changes.loading = false;
                self.changes.snapshot = None;
                self.changes.error = Some(error);
                self.changes.rebuild();
            }
            Msg::PatchLoaded { request, key, text } => {
                if request != self.changes.patch_request
                    || self.changes.patch_key.as_ref() != Some(&key)
                {
                    return;
                }
                if self.changes.cache.len() > 80 {
                    self.changes.cache.clear();
                }
                self.changes.cache.insert(key, text.clone());
                self.changes.note_patch(&text);
                self.changes.patch_text = Some(text);
                self.changes.patch_error = None;
                self.changes.patch_loading = false;
                self.changes.invalidate_patch_rows();
            }
            Msg::PatchFailed {
                request,
                key,
                error,
            } => {
                if request != self.changes.patch_request
                    || self.changes.patch_key.as_ref() != Some(&key)
                {
                    return;
                }
                self.changes.patch_loading = false;
                self.changes.patch_text = None;
                self.changes.patch_width = 0;
                self.changes.patch_error = Some(error);
                self.changes.invalidate_patch_rows();
            }
            Msg::ScanLoaded {
                token,
                dir,
                projects,
            } => {
                if let Some(state) = crate::app::msg_extra::last_build(&mut self.overlays) {
                    state.apply_scan(token, dir, projects);
                }
            }
            Msg::ScanFailed { token, error } => {
                if let Some(state) = crate::app::msg_extra::last_build(&mut self.overlays) {
                    state.apply_scan_error(token, error);
                }
            }
            Msg::BranchesLoaded { token, branches } => {
                if let Some(state) = crate::app::msg_extra::last_build(&mut self.overlays) {
                    state.apply_branches(token, branches);
                }
            }
            Msg::BranchesFailed { token, error } => {
                if let Some(state) = crate::app::msg_extra::last_build(&mut self.overlays) {
                    state.apply_branch_error(token, error);
                }
            }
            Msg::SuggestLoaded { token, names } => {
                if let Some(state) = crate::app::msg_extra::last_build(&mut self.overlays) {
                    state.apply_suggestions(token, names);
                }
            }
            Msg::SuggestFailed { token, error } => {
                if let Some(state) = crate::app::msg_extra::last_build(&mut self.overlays) {
                    state.apply_suggestion_error(token, error);
                }
            }
            Msg::JobQueued {
                id,
                remote,
                select_ref,
            } => {
                if let Some(job) = &mut self.activity.job
                    && job.id == id
                {
                    job.remote_id = Some(remote);
                }
                if let Some(select_ref) = select_ref {
                    if self.activity.job.as_ref().is_some_and(|job| job.id == id) {
                        self.job_select.insert(id, Some(select_ref));
                    } else {
                        self.pending_select_ref = Some(select_ref);
                        self.request_list();
                    }
                }
            }
            Msg::JobStarted { id, remote, pid } => {
                if let Some(job) = &mut self.activity.job
                    && job.id == id
                {
                    job.remote_id = Some(remote);
                    job.pid = pid;
                }
            }
            Msg::JobLine { id, text, level } => {
                if self.activity.job.as_ref().is_some_and(|job| job.id == id) {
                    let kind = match level {
                        LineLevel::Output => LogKind::Output,
                        LineLevel::Stderr => LogKind::Stderr,
                    };
                    self.activity.push(kind, &text);
                }
            }
            Msg::JobDone {
                id,
                ok,
                code,
                duration,
                error,
            } => {
                if self.activity.job.as_ref().is_none_or(|job| job.id != id) {
                    return;
                }
                let title = self
                    .activity
                    .job
                    .as_ref()
                    .map(|job| job.title.clone())
                    .unwrap_or_default();
                self.activity
                    .finish(self.lang, ok, code, duration, error.as_deref());
                let select_ref = self.job_select.remove(&id).flatten();
                if ok {
                    if let Some(reference) = select_ref {
                        self.pending_select_ref = Some(reference);
                    }
                    let text = self.tr("{title} · done", &[("title", &title)]);
                    self.toast(ToastKind::Success, text);
                } else {
                    self.pending_handoff = None;
                    let text = self.tr("{title} · failed", &[("title", &title)]);
                    self.toast(ToastKind::Error, text);
                }
                self.upgrade_finished(ok);
                self.request_list();
                self.request_snapshot(true);
                self.request_stats(true);
                self.request_disk(true);
                if self.view == View::Changes {
                    self.request_diff(true);
                } else {
                    self.changes.reset();
                }
            }
            Msg::JobRejected { id, error } => {
                if self.activity.job.as_ref().is_some_and(|job| job.id == id) {
                    self.pending_handoff = None;
                    self.cancel_upgrade();
                    let title = self
                        .activity
                        .job
                        .as_ref()
                        .map(|job| job.title.clone())
                        .unwrap_or_default();
                    self.activity.finish(
                        self.lang,
                        false,
                        None,
                        Duration::ZERO,
                        Some(error.as_str()),
                    );
                    self.job_select.remove(&id);
                    let text = self.tr("{title} · failed", &[("title", &title)]);
                    self.toast(ToastKind::Error, text);
                }
            }
            Msg::AgentToolsLoaded { tools } => {
                if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
                    state.apply_tools(tools);
                }
            }
            Msg::AgentToolsFailed { error } => {
                if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
                    state.fail_tools(error);
                }
            }
            Msg::AgentAttached { attachment } => {
                let label = match self.overlays.last() {
                    Some(Overlay::AgentTools(state)) => state
                        .current_tool()
                        .map(|tool| tool.name.clone())
                        .unwrap_or_else(|| attachment.tool.clone()),
                    _ => attachment.tool.clone(),
                };
                if matches!(self.overlays.last(), Some(Overlay::AgentTools(_))) {
                    self.overlays.pop();
                }
                let text = self.tr(
                    "{label} · {name} · Attached",
                    &[("label", &label), ("name", &attachment.name)],
                );
                self.toast(ToastKind::Success, text);
                task::open_agent(
                    self.tx.clone(),
                    self.client.clone(),
                    attachment.tool.clone(),
                    attachment.path.clone(),
                    label,
                    attachment.name.clone(),
                );
            }
            Msg::AgentOpened {
                label,
                name,
                method,
                error,
            } => match error {
                Some(error) => {
                    let text = self.tr(
                        "{label} · {name} · Open failed: {error}",
                        &[("label", &label), ("name", &name), ("error", &error)],
                    );
                    self.toast(ToastKind::Error, text);
                }
                None => {
                    let detail = if method == "window" {
                        self.t("Opened in a new window")
                    } else {
                        self.t("Switched to it")
                    };
                    let text = self.tr(
                        "{label} · {name} · {detail}",
                        &[("label", &label), ("name", &name), ("detail", detail)],
                    );
                    self.toast(ToastKind::Success, text);
                }
            },
            Msg::AgentAttachFailed { error } => {
                if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
                    state.attaching = false;
                    state.error = Some(error.clone());
                }
                let text = self.tr("Attach failed: {error}", &[("error", &error)]);
                self.toast(ToastKind::Error, text);
            }
            Msg::SettingsSaved { request, payload } => {
                self.on_settings_saved(request, payload);
            }
            Msg::SettingsSaveFailed { request, error } => {
                self.on_settings_failed(request, &error);
            }
            Msg::RemovalPlanLoaded { token, plan } => {
                self.on_removal_plan_loaded(token, plan);
            }
            Msg::RemovalPlanFailed { token, error } => {
                self.on_removal_plan_failed(token, &error);
            }
            Msg::BuildPreviewLoaded { token, preview } => {
                self.on_build_preview_loaded(token, preview);
            }
            Msg::BuildPreviewFailed { token, error } => {
                self.on_build_preview_failed(token, &error);
            }
            Msg::AgentPreviewLoaded { token, preview } => {
                self.on_agent_preview_loaded(token, preview);
            }
            Msg::AgentPreviewFailed { token, error } => {
                self.on_agent_preview_failed(token, &error);
            }
            Msg::Update(message) => self.apply_update(message),
            Msg::CoreConnected => {
                let reconnected = !self.core_connected;
                self.core_connected = true;
                self.core_error = None;
                if reconnected {
                    self.request_list();
                    self.request_snapshot(true);
                    self.request_stats(true);
                    self.request_disk(true);
                    self.request_update(false);
                    self.request_runtime(true);
                    if self.view == View::Changes {
                        self.request_diff(true);
                    }
                }
            }
            Msg::CoreDisconnected(error) => {
                if self.core_connected {
                    self.core_connected = false;
                    self.core_error = Some(error.clone());
                    self.toast(ToastKind::Error, self.t("Core disconnected"));
                }
            }
            Msg::WorkspaceUpdated { id } => self.on_workspace_updated(&id),
        }
    }
}
