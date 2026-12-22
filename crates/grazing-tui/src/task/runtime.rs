use super::*;
use grazing_client::RuntimeLogsPayload;

pub fn load_runtime(tx: Sender<Msg>, client: Client) {
    std::thread::spawn(move || {
        let message = match client.runtime() {
            Ok(payload) => Msg::RuntimeLoaded(payload),
            Err(error) => Msg::RuntimeFailed(format!("{error:#}")),
        };
        let _ = tx.send(message);
    });
}

pub fn load_runtime_logs(tx: Sender<Msg>, client: Client, workspace: String, source: String) {
    std::thread::spawn(move || {
        let message = match client.runtime_logs(&workspace, None) {
            Ok(RuntimeLogsPayload { lines, .. }) => Msg::RuntimeLogsLoaded { source, lines },
            Err(error) => Msg::RuntimeLogsFailed {
                source,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn activate_runtime(
    tx: Sender<Msg>,
    client: Client,
    workspace: String,
    params: std::collections::BTreeMap<String, String>,
) {
    std::thread::spawn(move || {
        let message = match client.activate_runtime(&workspace, &params) {
            Ok(status) => Msg::RuntimeActivateAccepted { workspace, status },
            Err(error) => Msg::RuntimeActivateFailed {
                workspace,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn stop_runtime(tx: Sender<Msg>, client: Client, workspace: String) {
    std::thread::spawn(move || {
        let message = match client.stop_runtime(&workspace) {
            Ok(status) => Msg::RuntimeStopAccepted { status },
            Err(error) => Msg::RuntimeStopFailed {
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}
