use super::*;

#[test]
fn opens_agent_tools_after_a_workspace_is_created() {
    use crate::overlay::{AgentStep, Overlay};
    use crate::task::Msg;
    let mut app = app_with(Some("parent"));
    let details = app.workspaces[0].clone();
    let reference = details.reference.clone();
    app.pending_handoff = Some(reference);
    app.handle(Msg::ListLoaded {
        workspaces: vec![details],
        warnings: Vec::new(),
    });
    let Some(Overlay::AgentTools(state)) = app.overlays.last() else {
        panic!("agent tools overlay did not open");
    };
    assert_eq!(state.step, AgentStep::Tools);
    assert_eq!(state.selected, 0);
    assert_eq!(state.input.value, "try the dashboard");
    for (width, height) in [(40, 10), (64, 16), (120, 40)] {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                crate::ui::render(&mut app, frame);
            })
            .unwrap();
    }
}

#[test]
fn skips_agent_tools_on_enter_over_nothing() {
    use crate::overlay::Overlay;
    use crate::task::Msg;
    let mut app = app_with(Some("parent"));
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    app.handle(Msg::AgentToolsLoaded {
        tools: vec![grazing_schema::AgentTool {
            id: "orca".to_string(),
            name: "Orca".to_string(),
            description: "create a project".to_string(),
            available: true,
            reason: None,
        }],
    });
    assert!(matches!(app.overlays.last(), Some(Overlay::AgentTools(_))));
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(app.overlays.is_empty());
}

#[test]
fn edits_the_agent_project_name_before_attaching() {
    use crate::overlay::{AgentStep, Overlay};
    use crate::task::Msg;
    let mut app = app_with(Some("parent"));
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    app.handle(Msg::AgentToolsLoaded {
        tools: vec![grazing_schema::AgentTool {
            id: "orca".to_string(),
            name: "Orca".to_string(),
            description: "create a project".to_string(),
            available: true,
            reason: None,
        }],
    });
    crate::keys::key(&mut app, key(KeyCode::Down));
    crate::keys::key(&mut app, key(KeyCode::Enter));
    let Some(Overlay::AgentTools(state)) = app.overlays.last() else {
        panic!("agent tools overlay closed");
    };
    assert_eq!(state.step, AgentStep::Name);
    assert_eq!(state.input.value, "try the dashboard");
    crate::keys::key(&mut app, key(KeyCode::Char('!')));
    assert_eq!(
        app.overlays
            .last()
            .and_then(|overlay| match overlay {
                Overlay::AgentTools(state) => Some(state.input.value.clone()),
                _ => None,
            })
            .unwrap(),
        "try the dashboard!"
    );
    app.handle(Msg::AgentAttached {
        attachment: grazing_schema::AgentAttachment {
            tool: "orca".to_string(),
            path: "/tmp".to_string(),
            name: "try the dashboard!".to_string(),
            id: Some("r1".to_string()),
            detail: None,
        },
    });
    assert!(app.overlays.is_empty());
}

#[test]
fn reports_an_unavailable_agent_tool() {
    use crate::overlay::Overlay;
    use crate::task::Msg;
    let mut app = app_with(Some("parent"));
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    app.handle(Msg::AgentToolsLoaded {
        tools: vec![grazing_schema::AgentTool {
            id: "orca".to_string(),
            name: "Orca".to_string(),
            description: "create a project".to_string(),
            available: false,
            reason: Some("orca was not found in PATH".to_string()),
        }],
    });
    crate::keys::key(&mut app, key(KeyCode::Down));
    crate::keys::key(&mut app, key(KeyCode::Enter));
    let Some(Overlay::AgentTools(state)) = app.overlays.last() else {
        panic!("agent tools overlay closed");
    };
    assert_eq!(state.error.as_deref(), Some("orca was not found in PATH"));
}

#[test]
fn renders_the_orca_option() {
    use crate::task::Msg;
    let mut app = app_with(Some("parent"));
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    app.handle(Msg::AgentToolsLoaded {
        tools: vec![grazing_schema::AgentTool {
            id: "orca".to_string(),
            name: "Orca".to_string(),
            description: "create a project for this workspace".to_string(),
            available: true,
            reason: None,
        }],
    });
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in buffer.area.y..buffer.area.bottom() {
        for x in buffer.area.x..buffer.area.right() {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("Orca"), "the Orca option was not rendered");
}

#[test]
fn offers_agent_tools_in_the_workspace_menu() {
    use crate::overlay::Overlay;
    let mut app = app_with(Some("parent"));
    app.open_context(None, None);
    let command = match app.overlays.last() {
        Some(Overlay::Context(context)) => context
            .items
            .iter()
            .find(|item| item.label == "attach to agent tool")
            .map(|item| item.command.clone()),
        _ => None,
    };
    let command = command.expect("the workspace menu has no agent tool entry");
    app.overlays.pop();
    app.execute(command);
    assert!(matches!(app.overlays.last(), Some(Overlay::AgentTools(_))));
    assert!(
        app.palette_items()
            .iter()
            .any(|item| item.label == "attach to agent tool")
    );
}

#[test]
fn reports_the_agent_window_after_attaching() {
    use crate::task::Msg;
    let mut app = app_with(Some("parent"));
    app.handle(Msg::AgentOpened {
        label: "Orca".to_string(),
        name: "demo".to_string(),
        method: "activate".to_string(),
        error: None,
    });
    let toast = app.toast.as_ref().expect("no toast after opening the tool");
    assert!(toast.text.contains("Orca"));
    assert!(toast.text.contains("switched"));
    app.handle(Msg::AgentOpened {
        label: "Orca".to_string(),
        name: "demo".to_string(),
        method: String::new(),
        error: Some("orca was not found".to_string()),
    });
    let toast = app.toast.as_ref().expect("no toast after a failed open");
    assert!(toast.text.contains("open failed"));
}
