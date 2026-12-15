use super::Msg;
use grazing_client::Client;
use grazing_schema::UpdateStatus;
use std::sync::mpsc::Sender;

#[derive(Debug)]
pub enum UpdateMsg {
    Loaded { status: UpdateStatus, manual: bool },
    Failed { error: String, manual: bool },
    Available(UpdateStatus),
}

pub fn load_update(tx: Sender<Msg>, client: Client, manual: bool) {
    std::thread::spawn(move || {
        let result = if manual {
            client.check_update()
        } else {
            client.update()
        };
        let message = match result {
            Ok(status) => Msg::Update(UpdateMsg::Loaded { status, manual }),
            Err(error) => Msg::Update(UpdateMsg::Failed {
                error: format!("{error:#}"),
                manual,
            }),
        };
        let _ = tx.send(message);
    });
}
