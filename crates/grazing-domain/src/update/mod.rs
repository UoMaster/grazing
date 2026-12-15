use anyhow::{Context, Result, bail};
use grazing_schema::UpdateStatus;
use semver::Version;
use serde::Deserialize;
use std::time::Duration;

mod install;

pub use install::{install, target};

pub const DEFAULT_UPDATE_API: &str =
    "https://api.github.com/repos/UoMaster/grazing/releases/latest";
pub const DEFAULT_RELEASE_BASE: &str = "https://github.com/UoMaster/grazing/releases/download";

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
    pub version: Version,
    pub url: Option<String>,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset_url(&self, name: &str) -> String {
        if let Some(asset) = self.assets.iter().find(|asset| asset.name == name) {
            return asset.url.clone();
        }
        format!("{}/{}/{}", release_base(), self.tag, name)
    }

    pub fn version_string(&self) -> String {
        self.version.to_string()
    }
}

#[derive(Deserialize)]
struct RawRelease {
    tag_name: String,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    assets: Vec<RawAsset>,
}

#[derive(Deserialize)]
struct RawAsset {
    name: String,
    browser_download_url: String,
}

pub fn parse_release(text: &str) -> Result<Release> {
    let raw: RawRelease =
        serde_json::from_str(text).context("GitHub release response is not valid JSON")?;
    let tag = raw.tag_name.trim().to_string();
    let stripped = tag.trim_start_matches(['v', 'V']);
    if stripped.is_empty() {
        bail!("GitHub release has no version tag");
    }
    let version =
        Version::parse(stripped).with_context(|| format!("invalid release version {tag}"))?;
    let assets = raw
        .assets
        .into_iter()
        .map(|asset| Asset {
            name: asset.name,
            url: asset.browser_download_url,
        })
        .collect();
    Ok(Release {
        tag,
        version,
        url: raw.html_url,
        assets,
    })
}

pub fn latest_release() -> Result<Release> {
    let api = update_api();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(&api)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .call()
        .with_context(|| format!("cannot reach {api}"))?;
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .context("cannot read GitHub release response")?;
    if !(200..300).contains(&status) {
        let detail = text.trim();
        if detail.is_empty() {
            bail!("GitHub release request failed with HTTP {status}");
        }
        bail!("GitHub release request failed with HTTP {status}: {detail}");
    }
    parse_release(&text)
}

pub fn status(current: &str, release: &Release) -> Result<UpdateStatus> {
    let current_version = parse_version(current)?;
    let available = release.version > current_version;
    Ok(UpdateStatus {
        current: current.trim_start_matches(['v', 'V']).to_string(),
        latest: Some(release.version_string()),
        available,
        url: release.url.clone(),
    })
}

pub fn check(current: &str) -> Result<UpdateStatus> {
    let release = latest_release()?;
    status(current, &release)
}

pub fn parse_version(input: &str) -> Result<Version> {
    let value = input.trim().trim_start_matches(['v', 'V']);
    Version::parse(value).with_context(|| format!("invalid version {input}"))
}

pub fn update_api() -> String {
    std::env::var("GRAZING_UPDATE_API")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_UPDATE_API.to_string())
}

pub fn release_base() -> String {
    std::env::var("GRAZING_RELEASE_BASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("GRAZING_BASE_URL")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .unwrap_or_else(|| DEFAULT_RELEASE_BASE.to_string())
        .trim_end_matches('/')
        .to_string()
}

pub(crate) fn user_agent() -> String {
    format!("grazing/{}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_in_semver_order() {
        let release =
            parse_release(r#"{"tag_name":"v0.9.0","html_url":"https://example.com","assets":[]}"#)
                .unwrap();
        let older = status("0.8.4", &release).unwrap();
        assert!(older.available);
        assert_eq!(older.latest.as_deref(), Some("0.9.0"));
        assert_eq!(older.url.as_deref(), Some("https://example.com"));
        let same = status("v0.9.0", &release).unwrap();
        assert!(!same.available);
        let newer = status("1.0.0", &release).unwrap();
        assert!(!newer.available);
    }

    #[test]
    fn rejects_invalid_release_versions() {
        assert!(parse_release(r#"{"tag_name":"nightly"}"#).is_err());
        assert!(parse_version("0.8").is_err());
    }
}
