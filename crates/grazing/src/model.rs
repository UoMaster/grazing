use crate::deepseek;
use crate::report;
use crate::util;
use anyhow::{Context, Result, bail};
use console::Term;
use dialoguer::{Password, Select, theme::ColorfulTheme};
use serde_json::json;
use std::path::Path;

mod config;

pub use config::{DEFAULT_BASE_URL, DEFAULT_MODEL, Provider};

#[derive(Debug, clap::Args)]
pub struct ModelArgs {
    #[command(subcommand)]
    action: ModelCommand,
}

#[derive(Debug, clap::Subcommand)]
enum ModelCommand {
    #[command(about = "Configure a model for AI branch names")]
    Login(LoginArgs),
    #[command(about = "Show the configured model")]
    Status(StatusArgs),
    #[command(about = "Remove stored model credentials")]
    Logout(LogoutArgs),
}

#[derive(Debug, clap::Args)]
struct LoginArgs {
    #[arg(long, value_name = "NAME", help = "Provider to configure")]
    provider: Option<String>,
    #[arg(long, value_name = "KEY", help = "API key; prompts when omitted")]
    api_key: Option<String>,
    #[arg(
        long,
        value_name = "MODEL",
        help = "Model to use; selected in a terminal, otherwise the saved or default model"
    )]
    model: Option<String>,
    #[arg(
        long,
        value_name = "URL",
        help = "API base URL, for a proxy or a compatible endpoint"
    )]
    base_url: Option<String>,
    #[arg(long, help = "Print the result as JSON")]
    json: bool,
}

#[derive(Debug, clap::Args)]
struct StatusArgs {
    #[arg(long, help = "Print the result as JSON")]
    json: bool,
}

#[derive(Debug, clap::Args)]
struct LogoutArgs {
    #[arg(long, value_name = "NAME", help = "Provider to remove")]
    provider: Option<String>,
    #[arg(long, help = "Print the result as JSON")]
    json: bool,
}

pub fn run(args: ModelArgs) -> Result<()> {
    match args.action {
        ModelCommand::Login(args) => login(args),
        ModelCommand::Status(args) => status(args),
        ModelCommand::Logout(args) => logout(args),
    }
}

pub fn active_provider() -> Result<Option<Provider>> {
    Ok(config::load()?.and_then(|config| config.provider().cloned()))
}

fn login(args: LoginArgs) -> Result<()> {
    let theme = ColorfulTheme::default();
    let provider_id = select_provider(args.provider.as_deref(), &theme)?;
    let base_url = resolve_base_url(args.base_url)?;
    let mut config = config::load()?.unwrap_or_default();
    let previous = config
        .provider_by_id(&provider_id)
        .map(|provider| provider.model.clone());
    let api_key = resolve_key(args.api_key, &theme)?;
    let models = deepseek::models(&api_key, &base_url)?;
    let model = select_model(args.model.as_deref(), &models, previous.as_deref(), &theme)?;
    config.upsert(Provider {
        id: provider_id.clone(),
        api_key,
        model: model.clone(),
        base_url: base_url.clone(),
    });
    let path = config::save(&config)?;
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "provider": provider_id,
                "model": model,
                "base_url": base_url,
                "config": path.display().to_string()
            }))?
        );
    } else {
        println!("logged in  {provider_id}");
        println!("model      {model}");
        println!("endpoint   {base_url}");
        println!("config     {}", util::display_path(&path));
    }
    Ok(())
}

fn status(args: StatusArgs) -> Result<()> {
    let path = config::path()?;
    let provider = config::load()?.and_then(|config| config.provider().cloned());
    match provider {
        Some(provider) => {
            let masked = mask_key(&provider.api_key);
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "configured": true,
                        "provider": provider.id,
                        "model": provider.model,
                        "base_url": provider.endpoint(),
                        "api_key": masked,
                        "config": path.display().to_string()
                    }))?
                );
            } else {
                println!("provider  {}", provider.id);
                println!("model     {}", provider.model);
                println!("endpoint  {}", provider.endpoint());
                println!("key       {masked}");
                println!("config    {}", util::display_path(&path));
            }
        }
        None => {
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "configured": false,
                        "config": path.display().to_string()
                    }))?
                );
            } else {
                println!("no model configured");
                println!("  run `grazing model login` to use AI branch names");
            }
        }
    }
    Ok(())
}

fn logout(args: LogoutArgs) -> Result<()> {
    let path = config::path()?;
    let mut config = match config::load()? {
        Some(config) => config,
        None => {
            print_logout(&args, None, false, &path)?;
            return Ok(());
        }
    };
    let target = match args.provider.as_deref() {
        Some(provider) => normalize_provider(provider)?,
        None => match config.provider() {
            Some(provider) => provider.id.clone(),
            None => {
                print_logout(&args, None, false, &path)?;
                return Ok(());
            }
        },
    };
    if !config.remove(&target) {
        bail!("provider {target} is not configured");
    }
    if config.providers.is_empty() {
        config::remove_file()?;
    } else {
        config::save(&config)?;
    }
    print_logout(&args, Some(&target), !config.providers.is_empty(), &path)?;
    Ok(())
}

fn print_logout(
    args: &LogoutArgs,
    provider: Option<&str>,
    configured: bool,
    path: &Path,
) -> Result<()> {
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "configured": configured,
                "removed": provider.is_some(),
                "provider": provider,
                "config": path.display().to_string()
            }))?
        );
    } else if let Some(provider) = provider {
        println!("logged out {provider}");
        println!("config     {}", util::display_path(path));
    } else {
        println!("no model configured");
    }
    Ok(())
}

fn select_provider(value: Option<&str>, theme: &ColorfulTheme) -> Result<String> {
    if let Some(value) = value {
        return normalize_provider(value);
    }
    if !util::is_interactive() || !Term::stderr().is_term() {
        return Ok("deepseek".to_string());
    }
    let providers = ["DeepSeek"];
    Select::with_theme(theme)
        .with_prompt("Provider")
        .items(providers)
        .default(0)
        .interact_opt()?
        .context("provider selection cancelled")?;
    Ok("deepseek".to_string())
}

fn normalize_provider(value: &str) -> Result<String> {
    let value = value.trim().to_ascii_lowercase();
    if value == "deepseek" {
        Ok(value)
    } else {
        bail!("provider {value} is not supported; use deepseek")
    }
}

fn resolve_base_url(value: Option<String>) -> Result<String> {
    let value = value
        .or_else(|| std::env::var("DEEPSEEK_BASE_URL").ok())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
    let value = value.trim().trim_end_matches('/').to_string();
    let lower = value.to_ascii_lowercase();
    if value.is_empty() || (!lower.starts_with("https://") && !lower.starts_with("http://")) {
        bail!("base URL must start with https:// or http://");
    }
    Ok(value)
}

fn resolve_key(value: Option<String>, theme: &ColorfulTheme) -> Result<String> {
    if let Some(key) = value {
        return clean_key(&key);
    }
    if let Ok(key) = std::env::var("DEEPSEEK_API_KEY")
        && !key.trim().is_empty()
    {
        return clean_key(&key);
    }
    if !util::is_interactive() || !Term::stderr().is_term() {
        bail!("missing DeepSeek API key; pass --api-key or set DEEPSEEK_API_KEY");
    }
    eprintln!("  get a key at https://platform.deepseek.com/api_keys");
    loop {
        let key: String = Password::with_theme(theme)
            .with_prompt("DeepSeek API key")
            .interact()?;
        match clean_key(&key) {
            Ok(key) => return Ok(key),
            Err(error) => report::warning(&error.to_string()),
        }
    }
}

fn clean_key(value: &str) -> Result<String> {
    let key = value.trim();
    if key.is_empty() {
        bail!("API key cannot be empty");
    }
    if key.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        bail!("API key cannot contain whitespace or control characters");
    }
    Ok(key.to_string())
}

fn select_model(
    value: Option<&str>,
    models: &[String],
    previous: Option<&str>,
    theme: &ColorfulTheme,
) -> Result<String> {
    if models.is_empty() {
        bail!("DeepSeek returned no models for this API key");
    }
    if let Some(value) = value {
        let value = value.trim();
        if models.iter().any(|model| model == value) {
            return Ok(value.to_string());
        }
        bail!(
            "model {value} is not available; available models: {}",
            models.join(", ")
        );
    }
    let fallback = previous
        .filter(|model| models.iter().any(|entry| entry == model))
        .map(str::to_string)
        .or_else(|| {
            models
                .iter()
                .find(|model| model.as_str() == DEFAULT_MODEL)
                .cloned()
        })
        .unwrap_or_else(|| models[0].clone());
    if !util::is_interactive() || !Term::stderr().is_term() {
        return Ok(fallback);
    }
    let default = models
        .iter()
        .position(|model| model == &fallback)
        .unwrap_or(0);
    let labels: Vec<String> = models
        .iter()
        .map(|model| {
            if model == DEFAULT_MODEL {
                format!("{model}  fast, recommended")
            } else {
                model.clone()
            }
        })
        .collect();
    let index = Select::with_theme(theme)
        .with_prompt("Model")
        .items(&labels)
        .default(default)
        .interact_opt()?
        .context("model selection cancelled")?;
    Ok(models[index].clone())
}

fn mask_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}...{tail}")
}

#[cfg(test)]
mod tests {
    use super::mask_key;

    #[test]
    fn masks_api_keys() {
        assert_eq!(mask_key("short"), "****");
        assert_eq!(mask_key("sk-1234567890"), "sk-1...7890");
        assert!(!mask_key("sk-1234567890").contains("234567"));
    }
}
