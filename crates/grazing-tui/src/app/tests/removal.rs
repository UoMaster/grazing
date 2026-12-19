use super::info_helpers::*;
use super::*;
use crate::app::Command;
use crate::overlay::Overlay;
use crate::task::{JobSpec, Msg};

#[test]
fn removal_confirm_lists_all_projects_and_revalidates() {
    let mut app = app_with_projects(8);
    app.workspaces[0].reference = "parent/demo".to_string();
    app.workspaces[0].group = Some("parent".to_string());
    app.confirm_remove_workspace();
    let token = match app.overlays.last() {
        Some(Overlay::Confirm(confirm)) => {
            assert!(confirm.plan_loading);
            confirm.plan_token
        }
        _ => panic!("confirm overlay missing"),
    };
    let plan = removal_plan(8, false);
    app.handle(Msg::RemovalPlanLoaded {
        token,
        plan: plan.clone(),
    });
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("Remove workspace"), "{text}");
    assert!(text.contains("parent/demo"), "{text}");
    assert!(
        text.contains("Deletes the entire workspace directory"),
        "{text}"
    );
    assert!(text.contains("P1"), "{text}");
    for _ in 0..120 {
        crate::keys::key(&mut app, key(KeyCode::Char('j')));
    }
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("P8"), "{text}");
    assert!(text.contains("unmerged"), "{text}");

    crate::keys::key(&mut app, key(KeyCode::Char('b')));
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(app.activity.job.is_none());
    let Some(Overlay::Confirm(confirm)) = app.overlays.last() else {
        panic!("confirm overlay closed on blockers");
    };
    assert!(
        confirm
            .plan_error
            .as_deref()
            .unwrap_or("")
            .contains("Blocked"),
        "{:?}",
        confirm.plan_error
    );

    crate::keys::key(&mut app, key(KeyCode::Char('x')));
    crate::keys::key(&mut app, key(KeyCode::Char('f')));
    crate::keys::key(&mut app, key(KeyCode::Enter));
    let token = match app.overlays.last() {
        Some(Overlay::Confirm(confirm)) => {
            assert!(confirm.confirm_pending);
            confirm.plan_token
        }
        _ => panic!("confirm overlay missing"),
    };
    let mut changed = plan.clone();
    changed.projects[0].changes = 3;
    app.handle(Msg::RemovalPlanLoaded {
        token,
        plan: changed.clone(),
    });
    let Some(Overlay::Confirm(confirm)) = app.overlays.last() else {
        panic!("confirm overlay closed after state change");
    };
    assert!(!confirm.confirm_pending);
    assert!(
        confirm
            .plan_error
            .as_deref()
            .unwrap_or("")
            .contains("State changed"),
        "{:?}",
        confirm.plan_error
    );
    assert!(app.activity.job.is_none());

    crate::keys::key(&mut app, key(KeyCode::Enter));
    let token = match app.overlays.last() {
        Some(Overlay::Confirm(confirm)) => confirm.plan_token,
        _ => panic!("confirm overlay missing"),
    };
    app.handle(Msg::RemovalPlanLoaded {
        token,
        plan: changed,
    });
    assert!(app.overlays.is_empty());
    let job = app.activity.job.as_ref().expect("job did not start");
    assert!(job.title.contains("Remove"), "{}", job.title);
}

#[test]
fn removal_confirm_is_localized_and_scrollable() {
    let mut app = app_with_projects(8);
    app.set_language(zh());
    app.workspaces[0].reference = "parent/demo".to_string();
    app.confirm_remove_workspace();
    let token = match app.overlays.last() {
        Some(Overlay::Confirm(confirm)) => confirm.plan_token,
        _ => panic!("confirm overlay missing"),
    };
    app.handle(Msg::RemovalPlanLoaded {
        token,
        plan: removal_plan(8, true),
    });
    let text = render_text(&mut app, 120, 30);
    assert!(has(&text, "删除工作区"), "{text}");
    assert!(has(&text, "将删除整个工作区目录"), "{text}");
    assert!(has(&text, "分支将保留"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Char('b')));
    crate::keys::key(&mut app, key(KeyCode::Char('x')));
    for _ in 0..160 {
        crate::keys::key(&mut app, key(KeyCode::Char('j')));
    }
    let text = render_text(&mut app, 120, 30);
    assert!(has(&text, "未推送"), "{text}");
    assert!(has(&text, "未合并"), "{text}");
}

#[test]
fn run_dialog_lists_targets() {
    let mut app = app_with_projects(3);
    app.workspaces[0].projects[0].name = "A".to_string();
    app.workspaces[0].projects[1].name = "B".to_string();
    app.workspaces[0].projects[2].name = "C".to_string();
    app.execute(Command::Run);
    let text = render_text(&mut app, 120, 40);
    assert!(text.contains("Runs in all 3 projects: A, B, C"), "{text}");
    assert!(
        text.contains("Workspace: parent/demo") || text.contains("Workspace: demo"),
        "{text}"
    );
    app.overlays.clear();
    app.open_run(Some("B".to_string()));
    let text = render_text(&mut app, 120, 40);
    assert!(text.contains("Runs in project: B"), "{text}");
    assert!(text.contains("Workspace:"), "{text}");
}

#[test]
fn activity_records_job_title_and_detail() {
    let mut app = app_with_snapshot();
    app.start_job(JobSpec {
        id: 1,
        workspace: Some("abc".to_string()),
        title: "exec cargo test".to_string(),
        detail: Some("workspace demo · projects A, B".to_string()),
        args: vec!["exec".to_string()],
        select_ref: None,
    });
    let lines = app
        .activity
        .lines
        .iter()
        .map(|line| line.text.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(lines.contains("▸ exec cargo test"), "{lines}");
    assert!(lines.contains("workspace demo · projects A, B"), "{lines}");
    assert!(app.activity.job.is_some());
}
