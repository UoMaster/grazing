use super::support::*;
use crate::events::EventBus;
use grazing_protocol::RuntimeStopRequest;
use grazing_schema::RuntimePhase;

#[tokio::test]
async fn activates_health_checks_logs_and_remembers_params() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script(
        "activate.sh",
        r#"printf 'id=%s\nname=%s\npath=%s\nrepos=%s\nwebid=%s\n' "$GRAZING_WORKSPACE_ID" "$GRAZING_WORKSPACE_NAME" "$GRAZING_WORKSPACE_PATH" "$GRAZING_REPOS" "$GRAZING_PARAM_WEBID" > "$GRAZING_WORKSPACE_PATH/env.txt"
echo "activate ok""#,
    );
    let stop = fixture.script("stop.sh", "echo stop ok");
    let verify = fixture.script("verify.sh", "echo verify ok");
    let params = "[[runtime.params]]\nname = \"webid\"\ndefault = \"default\"\n";
    let extra = format!(
        "verify = \"{verify}\"\n[[runtime.services]]\nname = \"health\"\nurl = \"{}\"",
        server.url
    );
    fixture.write_contract(&fixture.contract_with(&activate, &stop, &extra, params));
    let events = EventBus::new(256);
    let mut receiver = events.subscribe();
    let manager = fixture.manager(events);
    let accepted = manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    assert_eq!(accepted.phase, RuntimePhase::Switching);
    assert_eq!(
        accepted
            .pending
            .as_ref()
            .map(|pending| pending.workspace_id.as_str()),
        Some("ws-a")
    );
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    assert_eq!(
        status.source,
        std::fs::canonicalize(&fixture.source)
            .unwrap()
            .to_string_lossy()
            .to_string()
    );
    assert_eq!(status.active.as_ref().unwrap().workspace_id, "ws-a");
    assert_eq!(
        status.active.as_ref().unwrap().params.get("webid").unwrap(),
        "default"
    );
    assert_eq!(status.services.len(), 1);
    assert_eq!(status.services[0].healthy, Some(true));
    assert!(status.verify.as_ref().unwrap().ok);
    let env = std::fs::read_to_string(fixture.workspace_a.join("env.txt")).unwrap();
    assert!(env.contains("id=ws-a"));
    assert!(env.contains("name=alpha"));
    assert!(env.contains("path="));
    assert!(env.contains("webid=default"));
    assert!(env.contains("repos={"));
    let logs = manager.logs("ws-a", None).await.unwrap();
    assert!(logs.lines.iter().any(|line| line.text == "activate ok"));
    assert!(logs.lines.iter().any(|line| line.text == "verify ok"));
    assert!(
        logs.lines
            .iter()
            .any(|line| line.text.contains("Running apps/alpha"))
    );
    let frames: Vec<_> = std::iter::from_fn(|| receiver.try_recv().ok()).collect();
    assert!(frames.iter().any(|frame| frame.name == "runtime.updated"));
    assert!(frames.iter().any(|frame| frame.name == "runtime.log"));

    manager
        .stop(RuntimeStopRequest {
            workspace: "ws-a".to_string(),
        })
        .await
        .unwrap();
    let stopped = wait_for(&manager, |phase| phase == RuntimePhase::Stopped).await;
    assert!(stopped.active.is_none());
    manager
        .activate(fixture.activate_request("ws-a", &[("webid", "custom")]))
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    assert_eq!(
        status.active.as_ref().unwrap().params.get("webid").unwrap(),
        "custom"
    );
    let env = std::fs::read_to_string(fixture.workspace_a.join("env.txt")).unwrap();
    assert!(env.contains("webid=custom"));
    manager
        .stop(RuntimeStopRequest {
            workspace: "ws-a".to_string(),
        })
        .await
        .unwrap();
    wait_for(&manager, |phase| phase == RuntimePhase::Stopped).await;
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    let env = std::fs::read_to_string(fixture.workspace_a.join("env.txt")).unwrap();
    assert!(env.contains("webid=custom"));
}

#[tokio::test]
async fn reports_missing_contract_and_unknown_params() {
    let fixture = Fixture::new();
    let manager = fixture.manager_default();
    let error = manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap_err();
    assert_eq!(error.code, "runtime_not_configured");
    let status = find_status(&manager).await;
    assert_eq!(status.phase, RuntimePhase::Unconfigured);
    assert!(!status.configured);
    let activate = fixture.script("activate.sh", "true");
    let stop = fixture.script("stop.sh", "true");
    fixture.write_contract(&fixture.contract_with(
        &activate,
        &stop,
        "",
        "[[runtime.params]]\nname = \"webid\"\n",
    ));
    let error = manager
        .activate(fixture.activate_request("ws-a", &[("missing", "1")]))
        .await
        .unwrap_err();
    assert_eq!(error.code, "unknown_runtime_param");
    assert_eq!(error.status.code(), 400);
}
