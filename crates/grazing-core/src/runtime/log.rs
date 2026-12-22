use crate::events::EventBus;
use grazing_protocol::event;
use grazing_schema::{RuntimeLogEvent, RuntimeLogLine};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

const LOG_LIMIT: usize = 5000;

#[derive(Default)]
struct LogState {
    seq: u64,
    lines: HashMap<String, VecDeque<RuntimeLogLine>>,
}

#[derive(Clone, Default)]
pub struct RuntimeLogs {
    state: Arc<Mutex<LogState>>,
}

impl RuntimeLogs {
    pub fn clear(&self, source: &str) {
        if let Ok(mut state) = self.state.lock() {
            state.lines.remove(source);
        }
    }

    pub fn push(
        &self,
        events: &EventBus,
        source: &str,
        stream: &str,
        text: String,
    ) -> RuntimeLogLine {
        let line = {
            let mut state = self.state.lock().unwrap();
            state.seq = state.seq.saturating_add(1);
            let line = RuntimeLogLine {
                seq: state.seq,
                at: super::now_millis(),
                stream: stream.to_string(),
                text,
            };
            let buffer = state.lines.entry(source.to_string()).or_default();
            if buffer.len() >= LOG_LIMIT {
                buffer.pop_front();
            }
            buffer.push_back(line.clone());
            line
        };
        events.publish(
            event::RUNTIME_LOG,
            &RuntimeLogEvent {
                source: source.to_string(),
                line: line.clone(),
            },
        );
        line
    }

    pub fn lines(&self, source: &str, limit: Option<usize>) -> Vec<RuntimeLogLine> {
        let Ok(state) = self.state.lock() else {
            return Vec::new();
        };
        let Some(buffer) = state.lines.get(source) else {
            return Vec::new();
        };
        let mut lines: Vec<RuntimeLogLine> = buffer.iter().cloned().collect();
        if let Some(limit) = limit {
            let len = lines.len();
            if limit < len {
                lines.drain(..len - limit);
            }
        }
        lines
    }
}
