use super::info_helpers::*;
use super::*;
use crate::overlay::Overlay;
use crate::task::Msg;
use grazing_schema::{Language, Settings, SettingsPayload};

#[test]
fn language_switches_immediately_and_persists() {
    let mut app = app_with_snapshot();
    assert_eq!(app.lang, Language::English);
    crate::keys::key(&mut app, key(KeyCode::Char('s')));
    assert!(matches!(app.overlays.last(), Some(Overlay::Settings(_))));
    let text = render_text(&mut app, 100, 30);
    assert!(text.contains("Settings"), "{text}");
    assert!(text.contains("General"), "{text}");
    assert!(text.contains("Language"), "{text}");
    assert!(text.contains("English"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.lang, zh());
    assert!(app.settings_saving);
    let text = render_text(&mut app, 100, 30);
    assert!(has(&text, "设置"), "{text}");
    assert!(has(&text, "通用"), "{text}");
    assert!(has(&text, "语言"), "{text}");
    assert!(has(&text, "简体中文"), "{text}");
    let request = app.settings_request;
    app.handle(Msg::SettingsSaved {
        request,
        payload: SettingsPayload {
            settings: Settings {
                version: 1,
                language: Some(zh()),
            },
            effective_language: zh(),
            warnings: Vec::new(),
        },
    });
    assert!(!app.settings_saving);
    assert_eq!(app.settings.language, Some(zh()));
    crate::keys::key(&mut app, key(KeyCode::Esc));
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "概览"), "{text}");
    assert!(has(&text, "改动"), "{text}");
    assert!(has(&text, "活动"), "{text}");
    assert!(has(&text, "领先"), "{text}");
    assert!(has(&text, "工作区 ·"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Char('?')));
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "按键"), "{text}");
    assert!(has(&text, "导航"), "{text}");
}

#[test]
fn settings_failure_reverts_and_reports() {
    let mut app = app_with_snapshot();
    app.open_settings();
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.lang, zh());
    let request = app.settings_request;
    app.handle(Msg::SettingsSaveFailed {
        request,
        error: "disk full".to_string(),
    });
    assert_eq!(app.lang, Language::English);
    let toast = app.toast.as_ref().expect("missing failure toast");
    assert!(
        toast.text.contains("Cannot save settings"),
        "{}",
        toast.text
    );
    assert!(toast.text.contains("disk full"), "{}", toast.text);
}

#[test]
fn applies_effective_system_language() {
    let mut app = app_with_snapshot();
    app.apply_settings(SettingsPayload {
        settings: Settings::default(),
        effective_language: zh(),
        warnings: Vec::new(),
    });
    assert_eq!(app.lang, zh());
    assert_eq!(
        crate::i18n::t(zh(), "missing translation key"),
        "missing translation key"
    );
}

#[test]
fn renders_views_and_overlays_in_chinese() {
    let mut app = app_with_snapshot();
    app.set_language(zh());
    for view in [View::Overview, View::Changes, View::Activity] {
        app.view = view;
        let text = render_text(&mut app, 120, 40);
        assert!(
            has(&text, "概览") || has(&text, "改动") || has(&text, "活动"),
            "{text}"
        );
    }
    app.open_help();
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "按键"), "{text}");
    app.overlays.clear();
    app.open_theme();
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "主题"), "{text}");
    assert!(has(&text, "当前"), "{text}");
    app.overlays.clear();
    app.open_palette();
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "命令"), "{text}");
    assert!(has(&text, "新建工作区"), "{text}");
    assert!(has(&text, "设置"), "{text}");
    app.overlays.clear();
    app.open_context(None, None);
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "删除工作区"), "{text}");
    assert!(has(&text, "获取远端更新"), "{text}");
}
