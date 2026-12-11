use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub service: bool,
    pub cli: PathBuf,
    pub version: String,
}
