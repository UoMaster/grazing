use anyhow::{Context, Result, bail};
use clap::Args;
use fs2::FileExt;
use grazing_domain::update;
use grazing_schema::JobStatus;
use serde_json::json;
use std::fs::{File, OpenOptions};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct UpgradeArgs {
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

pub fn run(args: UpgradeArgs) -> Result<()> {
    let current = env!("CARGO_PKG_VERSION");
    let release = update::latest_release()?;
    let status = update::status(current, &release)?;
    if !status.available {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "current": status.current,
                    "latest": status.latest,
                    "updated": false
                }))?
            );
        } else {
            println!("grazing {} is up to date", status.current);
        }
        return Ok(());
    }
    let _lock = acquire_lock()?;
    ensure_no_active_jobs()?;
    let latest = release.version_string();
    if !args.json {
        println!("updating grazing {} -> {latest}", status.current);
        println!("downloading release archive");
        println!("verifying checksum");
    }
    let path = update::install(&release)?;
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "current": status.current,
                "latest": latest,
                "updated": true,
                "path": path
            }))?
        );
    } else {
        println!("installed {}", crate::util::display_path(&path));
        println!("restart grazing to use v{latest}");
    }
    Ok(())
}

struct UpgradeLock {
    file: File,
}

impl Drop for UpgradeLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

fn acquire_lock() -> Result<UpgradeLock> {
    let directory = crate::util::home_dir()?.join(".grazing");
    std::fs::create_dir_all(&directory)
        .with_context(|| format!("cannot create {}", directory.display()))?;
    let path: PathBuf = directory.join("upgrade.lock");
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .with_context(|| format!("cannot open {}", path.display()))?;
    if file.try_lock_exclusive().is_err() {
        bail!("another grazing upgrade is already running");
    }
    Ok(UpgradeLock { file })
}

fn ensure_no_active_jobs() -> Result<()> {
    let path = crate::service::registration_path()?;
    let Some(registration) = crate::service::read(&path)? else {
        return Ok(());
    };
    if !crate::service::probe(&registration) {
        return Ok(());
    }
    let client = grazing_client::Client::new(registration.clone());
    let jobs = client
        .jobs()
        .context("cannot inspect running core jobs before upgrading")?;
    let own = std::env::var("GRAZING_JOB_ID").ok();
    let pid = std::process::id();
    let active = jobs.iter().any(|job| {
        matches!(job.status, JobStatus::Queued | JobStatus::Running)
            && own.as_deref() != Some(job.id.as_str())
            && job.pid != Some(pid)
    });
    if active {
        bail!(
            "core {} has active jobs; finish or cancel them before upgrading",
            registration.version
        );
    }
    Ok(())
}
