use crate::registry::WorkspaceRecord;
use crate::tui::task::Msg;
use crate::usage;
use std::sync::mpsc::Sender;

pub fn load_stats(tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let runtime = usage::runtime();
        let memory = usage::memory();
        let _ = tx.send(Msg::StatsLoaded { runtime, memory });
    });
}

pub fn load_disk(tx: Sender<Msg>, workspaces: Vec<WorkspaceRecord>) {
    std::thread::spawn(move || {
        let disk = usage::scan_disk(&workspaces);
        let _ = tx.send(Msg::DiskLoaded { disk });
    });
}
