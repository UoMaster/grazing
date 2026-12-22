use super::{Client, Event};
use anyhow::Result;
use grazing_protocol::{JobOutputEvent, RuntimeLogEvent, WorkspaceEvent, event as names};
use grazing_schema::{JobSnapshot, RuntimeProjectStatus, UpdateStatus};
use std::io::{BufRead, BufReader};
use std::sync::mpsc::Sender;
use std::time::Duration;

pub fn spawn_events(tx: Sender<Event>, client: Client) {
    std::thread::spawn(move || {
        loop {
            match client.events() {
                Ok(reader) => {
                    if tx.send(Event::Connected).is_err() {
                        break;
                    }
                    if !read_events(reader, &tx) {
                        break;
                    }
                }
                Err(error) => {
                    if tx.send(Event::Disconnected(format!("{error:#}"))).is_err() {
                        break;
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

fn read_events(reader: ureq::BodyReader<'static>, tx: &Sender<Event>) -> bool {
    let mut event = String::new();
    let mut data = String::new();
    for line in BufReader::new(reader).lines() {
        let Ok(line) = line else {
            return true;
        };
        if line.is_empty() {
            if !event.is_empty() && !data.is_empty() && handle_event(tx, &event, &data).is_err() {
                return false;
            }
            event.clear();
            data.clear();
            continue;
        }
        if let Some(value) = line.strip_prefix("event:") {
            event = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("data:") {
            data.push_str(value.trim());
        }
    }
    true
}

fn handle_event(tx: &Sender<Event>, event: &str, data: &str) -> Result<()> {
    match event {
        names::CONNECTED => {
            tx.send(Event::Connected)
                .map_err(|error| anyhow::anyhow!(error))?;
        }
        names::JOB_QUEUED | names::JOB_STARTED | names::JOB_FINISHED => {
            let Ok(snapshot) = serde_json::from_str::<JobSnapshot>(data) else {
                return Ok(());
            };
            let message = match event {
                names::JOB_QUEUED => Event::JobQueued(snapshot),
                names::JOB_STARTED => Event::JobStarted(snapshot),
                _ => Event::JobFinished(snapshot),
            };
            tx.send(message).map_err(|error| anyhow::anyhow!(error))?;
        }
        names::JOB_OUTPUT => {
            let Ok(output) = serde_json::from_str::<JobOutputEvent>(data) else {
                return Ok(());
            };
            let Some(client_id) = output.client_id else {
                return Ok(());
            };
            tx.send(Event::JobOutput {
                job: output.job,
                client_id,
                stream: output.stream,
                line: output.line,
            })
            .map_err(|error| anyhow::anyhow!(error))?;
        }
        names::RUNTIME_UPDATED => {
            let Ok(status) = serde_json::from_str::<RuntimeProjectStatus>(data) else {
                return Ok(());
            };
            tx.send(Event::RuntimeUpdated(Box::new(status)))
                .map_err(|error| anyhow::anyhow!(error))?;
        }
        names::RUNTIME_LOG => {
            let Ok(event) = serde_json::from_str::<RuntimeLogEvent>(data) else {
                return Ok(());
            };
            tx.send(Event::RuntimeLog(event))
                .map_err(|error| anyhow::anyhow!(error))?;
        }
        names::WORKSPACE_UPDATED => {
            let Ok(workspace) = serde_json::from_str::<WorkspaceEvent>(data) else {
                return Ok(());
            };
            tx.send(Event::WorkspaceUpdated(workspace.id))
                .map_err(|error| anyhow::anyhow!(error))?;
        }
        names::UPDATE_AVAILABLE => {
            let Ok(status) = serde_json::from_str::<UpdateStatus>(data) else {
                return Ok(());
            };
            tx.send(Event::UpdateAvailable(status))
                .map_err(|error| anyhow::anyhow!(error))?;
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_job_output_and_finish_events() {
        let (tx, rx) = std::sync::mpsc::channel();
        handle_event(
            &tx,
            names::JOB_OUTPUT,
            r#"{"job":"abc","client_id":3,"stream":"stderr","line":"boom"}"#,
        )
        .unwrap();
        match rx.recv().unwrap() {
            Event::JobOutput {
                client_id,
                stream,
                line,
                ..
            } => {
                assert_eq!(client_id, 3);
                assert_eq!(stream, "stderr");
                assert_eq!(line, "boom");
            }
            _ => panic!("expected job output"),
        }
        handle_event(
            &tx,
            names::JOB_FINISHED,
            r#"{"id":"abc","client_id":3,"workspace":null,"title":"test","status":"succeeded","pid":9,"started_at":10,"finished_at":25,"exit_code":0,"error":null}"#,
        )
        .unwrap();
        match rx.recv().unwrap() {
            Event::JobFinished(snapshot) => {
                assert_eq!(snapshot.client_id, Some(3));
                assert_eq!(snapshot.status, grazing_schema::JobStatus::Succeeded);
            }
            _ => panic!("expected job finish"),
        }
        handle_event(&tx, names::WORKSPACE_UPDATED, r#"{"id":"abc"}"#).unwrap();
        match rx.recv().unwrap() {
            Event::WorkspaceUpdated(id) => assert_eq!(id, "abc"),
            _ => panic!("expected workspace update"),
        }
        handle_event(
            &tx,
            names::RUNTIME_LOG,
            r#"{"source":"/tmp/apps","line":{"seq":1,"at":2,"stream":"stdout","text":"ready"}}"#,
        )
        .unwrap();
        match rx.recv().unwrap() {
            Event::RuntimeLog(event) => {
                assert_eq!(event.source, "/tmp/apps");
                assert_eq!(event.line.text, "ready");
            }
            _ => panic!("expected runtime log"),
        }
        handle_event(
            &tx,
            names::RUNTIME_UPDATED,
            r#"{"source":"/tmp/apps","name":"apps","configured":true,"phase":"running"}"#,
        )
        .unwrap();
        match rx.recv().unwrap() {
            Event::RuntimeUpdated(status) => {
                assert_eq!(status.source, "/tmp/apps");
                assert_eq!(status.phase, grazing_schema::RuntimePhase::Running);
            }
            _ => panic!("expected runtime update"),
        }
        handle_event(
            &tx,
            names::UPDATE_AVAILABLE,
            r#"{"current":"0.8.4","latest":"0.9.0","available":true,"url":null}"#,
        )
        .unwrap();
        match rx.recv().unwrap() {
            Event::UpdateAvailable(status) => {
                assert!(status.available);
                assert_eq!(status.latest.as_deref(), Some("0.9.0"));
            }
            _ => panic!("expected update event"),
        }
    }
}
