use grazing_schema::{JobSnapshot, JobStatus, LogLine};
use std::cmp::Reverse;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

const LOG_LIMIT: usize = 5000;

pub struct JobInner {
    pub snapshot: JobSnapshot,
    pub lines: VecDeque<LogLine>,
    pub cancel_requested: bool,
}

impl JobInner {
    pub fn new(snapshot: JobSnapshot) -> Self {
        Self {
            snapshot,
            lines: VecDeque::new(),
            cancel_requested: false,
        }
    }

    pub fn start(&mut self, pid: Option<u32>) {
        self.snapshot.status = JobStatus::Running;
        self.snapshot.pid = pid;
    }

    pub fn push_line(&mut self, line: LogLine) {
        if self.lines.len() >= LOG_LIMIT {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    pub fn finish(&mut self, status: JobStatus, exit_code: Option<i32>, error: Option<String>) {
        self.snapshot.status = status;
        self.snapshot.exit_code = exit_code;
        self.snapshot.error = error;
        self.snapshot.finished_at = Some(now_millis());
    }
}

#[derive(Clone, Default)]
pub struct JobStore {
    jobs: Arc<RwLock<HashMap<String, Arc<Mutex<JobInner>>>>>,
}

impl JobStore {
    pub fn insert(&self, id: String, inner: Arc<Mutex<JobInner>>) {
        if let Ok(mut jobs) = self.jobs.write() {
            jobs.insert(id, inner);
        }
    }

    pub fn get(&self, id: &str) -> Option<Arc<Mutex<JobInner>>> {
        self.jobs.read().ok().and_then(|jobs| jobs.get(id).cloned())
    }

    pub fn snapshots(&self) -> Vec<JobSnapshot> {
        let Ok(jobs) = self.jobs.read() else {
            return Vec::new();
        };
        let mut snapshots = jobs
            .values()
            .filter_map(|inner| inner.lock().ok().map(|inner| inner.snapshot.clone()))
            .collect::<Vec<_>>();
        snapshots.sort_by_key(|snapshot| Reverse(snapshot.started_at));
        snapshots
    }

    pub fn logs(&self, id: &str) -> Option<Vec<LogLine>> {
        let inner = self.get(id)?;
        let inner = inner.lock().ok()?;
        Some(inner.lines.iter().cloned().collect())
    }
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}
