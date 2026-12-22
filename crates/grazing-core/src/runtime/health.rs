use crate::runtime::command::CommandOutcome;
use grazing_schema::{RuntimeServiceSpec, RuntimeServiceStatus};
use std::time::{Duration, Instant};

pub async fn probe_service(spec: RuntimeServiceSpec, timeout: Duration) -> RuntimeServiceStatus {
    let started = Instant::now();
    let url = spec.url.clone();
    let result = tokio::task::spawn_blocking(move || probe_blocking(&url, timeout)).await;
    let checked_at = super::now_millis();
    let latency_ms = started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
    match result {
        Ok(Ok(status_code)) => RuntimeServiceStatus {
            name: spec.name,
            url: spec.url,
            healthy: Some((200..400).contains(&status_code)),
            status_code: Some(status_code),
            error: if (200..400).contains(&status_code) {
                None
            } else {
                Some(format!("HTTP {status_code}"))
            },
            latency_ms: Some(latency_ms),
            checked_at: Some(checked_at),
        },
        Ok(Err(error)) => RuntimeServiceStatus {
            name: spec.name,
            url: spec.url,
            healthy: Some(false),
            status_code: None,
            error: Some(error),
            latency_ms: Some(latency_ms),
            checked_at: Some(checked_at),
        },
        Err(_) => RuntimeServiceStatus {
            name: spec.name,
            url: spec.url,
            healthy: Some(false),
            status_code: None,
            error: Some("health check task failed".to_string()),
            latency_ms: Some(latency_ms),
            checked_at: Some(checked_at),
        },
    }
}

fn probe_blocking(url: &str, timeout: Duration) -> Result<u16, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout.max(Duration::from_millis(50))))
        .http_status_as_error(false)
        .build()
        .into();
    match agent.get(url).call() {
        Ok(response) => Ok(response.status().as_u16()),
        Err(error) => Err(format!("{error}")),
    }
}

pub async fn probe_all(
    specs: &[RuntimeServiceSpec],
    timeout: Duration,
) -> Vec<RuntimeServiceStatus> {
    let handles: Vec<_> = specs
        .iter()
        .cloned()
        .map(|spec| tokio::spawn(probe_service(spec, timeout)))
        .collect();
    let mut statuses = Vec::with_capacity(handles.len());
    for (handle, spec) in handles.into_iter().zip(specs.iter()) {
        match handle.await {
            Ok(status) => statuses.push(status),
            Err(_) => statuses.push(RuntimeServiceStatus {
                name: spec.name.clone(),
                url: spec.url.clone(),
                healthy: Some(false),
                status_code: None,
                error: Some("health check task failed".to_string()),
                latency_ms: None,
                checked_at: Some(super::now_millis()),
            }),
        }
    }
    statuses
}

pub async fn wait_healthy(
    specs: &[RuntimeServiceSpec],
    timeout: Duration,
) -> Vec<RuntimeServiceStatus> {
    if specs.is_empty() {
        return Vec::new();
    }
    let deadline = Instant::now() + timeout.max(Duration::from_millis(100));
    let mut last = probe_all(specs, timeout.min(Duration::from_secs(2))).await;
    loop {
        if last.iter().all(|service| service.healthy == Some(true)) {
            return last;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(250).min(remaining)).await;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return last;
        }
        last = probe_all(specs, remaining.min(Duration::from_secs(2))).await;
    }
}

pub fn all_healthy(statuses: &[RuntimeServiceStatus]) -> bool {
    statuses.iter().all(|service| service.healthy == Some(true))
}

pub fn summary_error(statuses: &[RuntimeServiceStatus]) -> Option<String> {
    let failed: Vec<String> = statuses
        .iter()
        .filter(|service| service.healthy != Some(true))
        .map(|service| {
            let detail = service
                .error
                .clone()
                .or_else(|| service.status_code.map(|code| format!("HTTP {code}")))
                .unwrap_or_else(|| "unreachable".to_string());
            format!("{} ({detail})", service.name)
        })
        .collect();
    if failed.is_empty() {
        None
    } else {
        Some(format!("unhealthy services: {}", failed.join(", ")))
    }
}

pub fn outcome_error(outcome: &CommandOutcome, label: &str) -> Option<String> {
    if outcome.timed_out {
        return Some(format!("{label} timed out"));
    }
    if let Some(error) = &outcome.error {
        return Some(format!("{label} failed: {error}"));
    }
    if !outcome.success {
        let detail = outcome
            .exit_code
            .map(|code| format!("exit {code}"))
            .unwrap_or_else(|| "signal".to_string());
        return Some(format!("{label} failed ({detail})"));
    }
    None
}
