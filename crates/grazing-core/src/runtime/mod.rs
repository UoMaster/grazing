mod command;
mod contract;
mod engine;
mod health;
mod log;
mod ops;
mod ops_stop;
mod status;
mod store;

#[cfg(test)]
mod tests;

pub use engine::RuntimeManager;

pub(crate) fn now_millis() -> u64 {
    engine::now_millis()
}

pub(crate) fn now_secs() -> u64 {
    engine::now_secs()
}
