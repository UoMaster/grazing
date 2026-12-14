use super::*;

#[test]
fn parses_every_color_form() {
    assert_eq!(parse_color("#1e1e2e"), Some(Color::Rgb(30, 30, 46)));
    assert_eq!(parse_color("#abc"), Some(Color::Rgb(170, 187, 204)));
    assert_eq!(parse_color("rgb(1, 2, 3)"), Some(Color::Rgb(1, 2, 3)));
    assert_eq!(parse_color("cyan"), Some(Color::Cyan));
    assert_eq!(parse_color("reset"), Some(Color::Reset));
    assert_eq!(parse_color("nope"), None);
    assert_eq!(parse_color("#12"), None);
}

#[test]
fn resolves_built_in_names_and_aliases() {
    let config = ThemeConfig {
        name: Some("catppuccin-mocha".to_string()),
        ..ThemeConfig::default()
    };
    let (theme, name) = resolve(&config, Appearance::Dark);
    assert_eq!(name, "catppuccin");
    assert_eq!(theme.accent, Color::Rgb(137, 180, 250));
}

#[test]
fn unknown_theme_falls_back_to_grazing() {
    let config = ThemeConfig {
        name: Some("missing".to_string()),
        ..ThemeConfig::default()
    };
    let (theme, name) = resolve(&config, Appearance::Dark);
    assert_eq!(name, DEFAULT_THEME);
    assert_eq!(theme, super::super::Theme::grazing());
}

#[test]
fn auto_switch_uses_sibling_themes() {
    let config = ThemeConfig {
        name: Some("gruvbox".to_string()),
        auto_switch: true,
        ..ThemeConfig::default()
    };
    let (_, dark) = resolve(&config, Appearance::Dark);
    let (_, light) = resolve(&config, Appearance::Light);
    assert_eq!(dark, "gruvbox");
    assert_eq!(light, "gruvbox-light");
}

#[test]
fn custom_colors_layer_over_the_base() {
    let (config, diagnostics) = parse(
        r##"
[theme]
name = "nord"
[theme.custom]
accent = "#ff79c6"
panel_bg = "rgb(10, 20, 30)"
green = "green"
"##,
    );
    assert!(diagnostics.is_empty());
    let (theme, _) = resolve(&config, Appearance::Dark);
    assert_eq!(theme.accent, Color::Rgb(255, 121, 198));
    assert_eq!(theme.panel_bg, Color::Rgb(10, 20, 30));
    assert_eq!(theme.bg, Color::Rgb(10, 20, 30));
    assert_eq!(theme.green, Color::Green);
    assert!(theme.accent_fg.is_none());
}

#[test]
fn mode_overrides_apply_after_shared_overrides() {
    let (theme, diagnostics) = parse(
        r##"
[theme]
name = "catppuccin"
auto_switch = true
[theme.custom]
accent = "#010203"
[theme.custom.light]
accent = "#040506"
"##,
    );
    assert!(diagnostics.is_empty());
    let (dark, _) = resolve(&theme, Appearance::Dark);
    let (light, _) = resolve(&theme, Appearance::Light);
    assert_eq!(dark.accent, Color::Rgb(1, 2, 3));
    assert_eq!(light.accent, Color::Rgb(4, 5, 6));
}

#[test]
fn diagnostics_report_unknown_names_and_colors() {
    let (config, diagnostics) = parse(
        r##"
[theme]
name = "catppucin"
[theme.custom]
accent = "not-a-color"
"##,
    );
    assert_eq!(config.name.as_deref(), Some("catppucin"));
    assert_eq!(diagnostics.len(), 2);
    assert!(diagnostics[0].contains("theme.name"));
    assert!(diagnostics[1].contains("theme.custom.accent"));
}

#[test]
fn saves_without_losing_comments_or_other_keys() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(
        &path,
        "# keep me\n[theme]\nname = \"nord\" # old\nauto_switch = true\n\n[ui]\nmouse = true\n",
    )
    .unwrap();
    save_to(&path, "dracula").unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("# keep me"));
    assert!(text.contains("name = \"dracula\""));
    assert!(text.contains("auto_switch = false"));
    assert!(text.contains("[ui]"));
    let (config, diagnostics) = load_from(&path);
    assert!(diagnostics.is_empty());
    assert_eq!(config.name.as_deref(), Some("dracula"));
    assert!(!config.auto_switch);
}

#[test]
fn saves_a_new_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("config.toml");
    save_to(&path, "vesper").unwrap();
    let (config, _) = load_from(&path);
    assert_eq!(config.name.as_deref(), Some("vesper"));
}

#[test]
fn missing_file_uses_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let (config, diagnostics) = load_from(&dir.path().join("missing.toml"));
    assert_eq!(config.name, None);
    assert!(diagnostics.is_empty());
}

#[test]
fn saving_a_theme_keeps_custom_tables() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(
        &path,
        "[theme]\nname = \"nord\"\n\n[theme.custom]\naccent = \"#ff0000\"\n\n[theme.custom.light]\ntext = \"#111111\"\n",
    )
    .unwrap();
    save_to(&path, "dracula").unwrap();
    let (config, diagnostics) = load_from(&path);
    assert!(diagnostics.is_empty());
    assert_eq!(config.name.as_deref(), Some("dracula"));
    let custom = config.custom.unwrap();
    assert_eq!(custom.base.accent.as_deref(), Some("#ff0000"));
    assert_eq!(
        custom
            .light
            .as_ref()
            .and_then(|light| light.text.as_deref()),
        Some("#111111")
    );
}
