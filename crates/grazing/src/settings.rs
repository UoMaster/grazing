use crate::report;
use crate::util;
use anyhow::{Result, bail};
use grazing_domain::settings;
use grazing_schema::Language;
use serde_json::json;

#[derive(Debug, clap::Args)]
pub struct SettingsArgs {
    #[arg(
        long,
        value_name = "LANGUAGE",
        help = "Set the interface language: en, zh-CN, or system"
    )]
    pub language: Option<String>,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

pub fn run(args: SettingsArgs) -> Result<()> {
    let payload = match args.language.as_deref() {
        Some(value) => {
            let language = parse_language(value)?;
            settings::save_language(language)?
        }
        None => settings::load(),
    };
    for warning in &payload.warnings {
        report::warning(warning);
    }
    if args.json {
        let path = settings::path()?;
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "settings": payload.settings,
                "effective_language": payload.effective_language,
                "warnings": payload.warnings,
                "config": path.display().to_string()
            }))?
        );
        return Ok(());
    }
    let stored = match payload.settings.language {
        Some(language) => language.label(),
        None => "system default",
    };
    println!(
        "language   {} ({stored})",
        payload.effective_language.label()
    );
    println!("effective  {}", payload.effective_language.label());
    if let Ok(path) = settings::path() {
        println!("config     {}", util::display_path(&path));
    }
    Ok(())
}

pub fn parse_language(value: &str) -> Result<Option<Language>> {
    let trimmed = value.trim();
    if trimmed.eq_ignore_ascii_case("system")
        || trimmed.eq_ignore_ascii_case("default")
        || trimmed.eq_ignore_ascii_case("auto")
    {
        return Ok(None);
    }
    match Language::parse(trimmed) {
        Some(language) => Ok(Some(language)),
        None => bail!("unknown language {value:?}; use en, zh-CN, or system"),
    }
}
