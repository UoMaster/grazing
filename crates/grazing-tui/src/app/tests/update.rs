use super::*;
use crate::overlay::{ConfirmAction, Overlay};
use crate::task::{Msg, UpdateMsg};
use grazing_schema::UpdateStatus;

fn available() -> UpdateStatus {
    UpdateStatus {
        current: "0.8.4".to_string(),
        latest: Some("0.9.0".to_string()),
        available: true,
        url: Some("https://github.com/UoMaster/grazing/releases/tag/v0.9.0".to_string()),
    }
}

#[test]
fn renders_update_notice_and_opens_the_upgrade_confirm() {
    let mut app = app_with(Some("parent"));
    app.handle(Msg::Update(UpdateMsg::Available(available())));
    assert!(
        app.update
            .notice(grazing_schema::Language::English)
            .is_some()
    );
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let row = (0..120)
        .map(|x| buffer[(x, 0)].symbol())
        .collect::<String>();
    assert!(row.contains("v0.9.0 available"), "{row}");
    assert!(row.contains("u Upgrade"), "{row}");
    crate::keys::key(&mut app, key(KeyCode::Char('u')));
    match app.overlays.last() {
        Some(Overlay::Confirm(confirm)) => {
            assert!(matches!(
                &confirm.action,
                ConfirmAction::Upgrade { version } if version == "0.9.0"
            ));
        }
        _ => panic!("expected an upgrade confirmation"),
    }
}

#[test]
fn finishes_an_upgrade_with_a_restart_notice() {
    let mut app = app_with(Some("parent"));
    app.update.pending = Some("0.9.0".to_string());
    app.upgrade_finished(true);
    assert_eq!(app.update.installed.as_deref(), Some("0.9.0"));
    assert_eq!(
        app.update
            .notice(grazing_schema::Language::English)
            .map(|notice| notice.0),
        Some("✓ Updated to v0.9.0 · restart grazing".to_string())
    );
    assert!(
        app.update
            .notice(grazing_schema::Language::English)
            .is_some_and(|notice| notice.1)
    );
}

#[test]
fn manual_check_failure_is_reported() {
    let mut app = app_with(Some("parent"));
    app.handle(Msg::Update(UpdateMsg::Failed {
        error: "offline".to_string(),
        manual: true,
    }));
    let toast = app.toast.as_ref().expect("toast missing");
    assert!(toast.text.contains("offline"), "{}", toast.text);
}
