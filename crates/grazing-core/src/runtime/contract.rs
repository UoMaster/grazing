use grazing_schema::{RuntimeParamSpec, RuntimeServiceSpec};
use std::collections::HashSet;
use std::path::Path;
use toml_edit::{DocumentMut, Item};

pub const DEFAULT_HEALTH_TIMEOUT: u64 = 15;
pub const DEFAULT_COMMAND_TIMEOUT: u64 = 300;
const MAX_ITEMS: usize = 64;
const MAX_FILE_BYTES: u64 = 256 * 1024;

#[derive(Clone, Debug)]
pub struct RuntimeContract {
    pub activate: String,
    pub stop: String,
    pub verify: Option<String>,
    pub health_timeout: u64,
    pub command_timeout: u64,
    pub services: Vec<RuntimeServiceSpec>,
    pub params: Vec<RuntimeParamSpec>,
}

pub enum ContractState {
    Missing,
    Invalid(String),
    Ready(RuntimeContract),
}

impl RuntimeContract {
    pub fn defaults(&self) -> std::collections::BTreeMap<String, String> {
        self.params
            .iter()
            .map(|param| (param.name.clone(), param.default_value().to_string()))
            .collect()
    }

    pub fn service_specs(&self) -> Vec<RuntimeServiceSpec> {
        self.services.clone()
    }
}

pub fn read_contract(source: &Path) -> ContractState {
    let path = source.join(".grazing").join("runtime.toml");
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return ContractState::Missing;
        }
        Err(error) => {
            return ContractState::Invalid(format!("cannot read {}: {error}", path.display()));
        }
    };
    if metadata.len() > MAX_FILE_BYTES {
        return ContractState::Invalid(format!(
            "{} is too large ({} bytes)",
            path.display(),
            metadata.len()
        ));
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            return ContractState::Invalid(format!("cannot read {}: {error}", path.display()));
        }
    };
    match parse_contract(&text) {
        Ok(contract) => ContractState::Ready(contract),
        Err(error) => ContractState::Invalid(error),
    }
}

pub fn parse_contract(text: &str) -> Result<RuntimeContract, String> {
    let doc = text
        .parse::<DocumentMut>()
        .map_err(|error| format!("invalid runtime.toml: {error}"))?;
    let runtime = doc
        .get("runtime")
        .and_then(Item::as_table)
        .ok_or_else(|| "runtime.toml requires a [runtime] table".to_string())?;
    let activate = required_command(runtime.get("activate"), "runtime.activate")?;
    let stop = required_command(runtime.get("stop"), "runtime.stop")?;
    let verify = optional_command(runtime.get("verify"), "runtime.verify")?;
    let health_timeout = optional_timeout(
        runtime.get("health_timeout"),
        "runtime.health_timeout",
        DEFAULT_HEALTH_TIMEOUT,
    )?;
    let command_timeout = optional_timeout(
        runtime.get("command_timeout"),
        "runtime.command_timeout",
        DEFAULT_COMMAND_TIMEOUT,
    )?;
    let services = parse_services(runtime.get("services"))?;
    let params = parse_params(runtime.get("params"))?;
    Ok(RuntimeContract {
        activate,
        stop,
        verify,
        health_timeout,
        command_timeout,
        services,
        params,
    })
}

fn required_command(item: Option<&Item>, field: &str) -> Result<String, String> {
    let value = item
        .and_then(Item::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{field} must be a non-empty string"))?;
    Ok(value.to_string())
}

fn optional_command(item: Option<&Item>, field: &str) -> Result<Option<String>, String> {
    let Some(item) = item else {
        return Ok(None);
    };
    let value = item
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{field} must be a non-empty string"))?;
    Ok(Some(value.to_string()))
}

fn optional_timeout(item: Option<&Item>, field: &str, default: u64) -> Result<u64, String> {
    let Some(item) = item else {
        return Ok(default);
    };
    let value = item
        .as_integer()
        .ok_or_else(|| format!("{field} must be a positive integer"))?;
    if !(1..=86_400).contains(&value) {
        return Err(format!("{field} must be between 1 and 86400 seconds"));
    }
    Ok(value as u64)
}

fn parse_services(item: Option<&Item>) -> Result<Vec<RuntimeServiceSpec>, String> {
    let Some(item) = item else {
        return Ok(Vec::new());
    };
    let tables = item
        .as_array_of_tables()
        .ok_or_else(|| "runtime.services must use [[runtime.services]] tables".to_string())?;
    if tables.len() > MAX_ITEMS {
        return Err(format!(
            "runtime.services supports at most {MAX_ITEMS} entries"
        ));
    }
    let mut names = HashSet::new();
    let mut services = Vec::with_capacity(tables.len());
    for table in tables {
        let name = table
            .get("name")
            .and_then(Item::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| "runtime.services[].name must be a non-empty string".to_string())?;
        if name.len() > 128 {
            return Err(format!("service name {name} is too long"));
        }
        if !names.insert(name.to_string()) {
            return Err(format!("duplicate service name {name}"));
        }
        let url = table
            .get("url")
            .and_then(Item::as_str)
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .ok_or_else(|| format!("service {name} requires a non-empty url"))?;
        validate_url(url).map_err(|error| format!("service {name} has invalid url: {error}"))?;
        services.push(RuntimeServiceSpec {
            name: name.to_string(),
            url: url.to_string(),
        });
    }
    Ok(services)
}

fn parse_params(item: Option<&Item>) -> Result<Vec<RuntimeParamSpec>, String> {
    let Some(item) = item else {
        return Ok(Vec::new());
    };
    let tables = item
        .as_array_of_tables()
        .ok_or_else(|| "runtime.params must use [[runtime.params]] tables".to_string())?;
    if tables.len() > MAX_ITEMS {
        return Err(format!(
            "runtime.params supports at most {MAX_ITEMS} entries"
        ));
    }
    let mut names = HashSet::new();
    let mut params = Vec::with_capacity(tables.len());
    for table in tables {
        let name = table
            .get("name")
            .and_then(Item::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| "runtime.params[].name must be a non-empty string".to_string())?;
        validate_param_name(name)?;
        if !names.insert(name.to_string()) {
            return Err(format!("duplicate param name {name}"));
        }
        let label = match table.get("label") {
            None => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| format!("param {name} label must be a string"))?
                    .to_string(),
            ),
        };
        let default = match table.get("default") {
            None => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| format!("param {name} default must be a string"))?
                    .to_string(),
            ),
        };
        params.push(RuntimeParamSpec {
            name: name.to_string(),
            label,
            default,
        });
    }
    Ok(params)
}

fn validate_param_name(name: &str) -> Result<(), String> {
    if name.len() > 64
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(format!(
            "param name {name} must contain only ASCII letters, digits, and underscores"
        ));
    }
    Ok(())
}

pub fn validate_url(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .ok_or_else(|| "url must start with http:// or https://".to_string())?;
    let host = rest.split('/').next().unwrap_or_default();
    if host.is_empty() {
        return Err("url is missing a host".to_string());
    }
    if url.chars().any(char::is_whitespace) {
        return Err("url cannot contain whitespace".to_string());
    }
    Ok(())
}
