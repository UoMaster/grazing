use anyhow::{Context, Result};
use clap::Args;
use grazing_server::Config;

#[derive(Debug, Args)]
pub struct ServeArgs {
    #[arg(long, default_value = "127.0.0.1", help = "Address to bind")]
    pub host: String,
    #[arg(long, default_value_t = 47821, help = "Port to bind")]
    pub port: u16,
    #[arg(long, help = "Run as the managed background service")]
    pub service: bool,
}

pub fn run(args: ServeArgs) -> Result<()> {
    let cli = std::env::current_exe().context("cannot locate the grazing executable")?;
    grazing_server::serve(Config {
        host: args.host,
        port: args.port,
        service: args.service,
        cli,
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
