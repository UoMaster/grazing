use super::Msg;
use grazing_client::Client;
use std::sync::mpsc::Sender;

pub fn load_agent_tools(tx: Sender<Msg>, client: Client) {
    std::thread::spawn(move || {
        let message = match client.agent_tools() {
            Ok(tools) => Msg::AgentToolsLoaded { tools },
            Err(error) => Msg::AgentToolsFailed {
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn attach_agent(tx: Sender<Msg>, client: Client, tool: String, path: String, name: String) {
    std::thread::spawn(move || {
        let message = match client.agent_attach(&tool, &path, &name) {
            Ok(attachment) => Msg::AgentAttached { attachment },
            Err(error) => Msg::AgentAttachFailed {
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn open_agent(
    tx: Sender<Msg>,
    client: Client,
    tool: String,
    path: String,
    label: String,
    name: String,
) {
    std::thread::spawn(move || {
        let message = match client.agent_open(&tool, &path) {
            Ok(activation) => Msg::AgentOpened {
                label,
                name,
                method: activation.method,
                error: None,
            },
            Err(error) => Msg::AgentOpened {
                label,
                name,
                method: String::new(),
                error: Some(format!("{error:#}")),
            },
        };
        let _ = tx.send(message);
    });
}
