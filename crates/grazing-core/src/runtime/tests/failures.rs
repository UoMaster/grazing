use super::support::*;
use grazing_protocol::RuntimeStopRequest;
use grazing_schema::RuntimePhase;

#[tokio::test]
async fn fails_when_activate_command_fails() {
    let fixture = Fixture::new();
    let activate = fixture.script("activate.sh", "echo boom >&2; exit 3");
    let stop = fixture.script("stop.sh", "true");
    fixture.write_contract(&fixture.contract_with(&activate, &stop, "", ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Failed).await;
    assert!(status.active.is_none());
    assert!(
        status
            .last_error
            .as_deref()
            .unwrap()
            .contains("activate failed")
    );
    let logs = manager.logs("ws-a", None).await.unwrap();
    assert!(
        logs.lines
            .iter()
            .any(|line| line.text == "boom" && line.stream == "stderr")
    );
}

#[tokio::test]
async fn fails_when_health_check_does_not_converge() {
    let fixture = Fixture::new();
    let activate = fixture.script("activate.sh", "echo started");
    let stop = fixture.script("stop.sh", "true");
    let extra = "[[runtime.services]]\nname = \"down\"\nurl = \"http://127.0.0.1:9/health\"";
    fixture.write_contract(&fixture.contract_with(&activate, &stop, extra, ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Failed).await;
    assert!(
        status
            .last_error
            .as_deref()
            .unwrap()
            .contains("unhealthy services")
    );
    assert_eq!(status.phase, RuntimePhase::Failed);
}

#[tokio::test]
async fn fails_when_verify_command_fails() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script("activate.sh", "true");
    let stop = fixture.script("stop.sh", "true");
    let verify = fixture.script("verify.sh", "echo wrong identity; exit 2");
    let extra = format!(
        "verify = \"{verify}\"\n[[runtime.services]]\nname = \"health\"\nurl = \"{}\"",
        server.url
    );
    fixture.write_contract(&fixture.contract_with(&activate, &stop, &extra, ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Failed).await;
    assert!(
        status
            .last_error
            .as_deref()
            .unwrap()
            .contains("verify failed")
    );
    assert!(!status.verify.as_ref().unwrap().ok);
}

#[tokio::test]
async fn rollback_restores_the_previous_workspace() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script(
        "activate.sh",
        r#"if [ "$GRAZING_WORKSPACE_ID" = "ws-b" ]; then echo "cannot start beta"; exit 1; fi
echo "started $GRAZING_WORKSPACE_ID""#,
    );
    let stop = fixture.script("stop.sh", "true");
    let extra = format!(
        "[[runtime.services]]\nname = \"health\"\nurl = \"{}\"",
        server.url
    );
    fixture.write_contract(&fixture.contract_with(&activate, &stop, &extra, ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    manager
        .activate(fixture.activate_request("ws-b", &[]))
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    assert_eq!(status.active.as_ref().unwrap().workspace_id, "ws-a");
    let error = status.last_error.unwrap();
    assert!(error.contains("switch to apps/beta failed"));
    assert!(error.contains("rolled back"));
    let logs = manager.logs("ws-b", None).await.unwrap();
    assert!(
        logs.lines
            .iter()
            .any(|line| line.text.contains("Rolling back"))
    );
    assert!(
        logs.lines
            .iter()
            .any(|line| line.text.contains("Rolled back to apps/alpha"))
    );
}

#[tokio::test]
async fn reports_failed_rollback_but_keeps_old_active() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script(
        "activate.sh",
        r#"if [ "$GRAZING_WORKSPACE_ID" = "ws-b" ]; then exit 1; fi
if [ -f "$GRAZING_WORKSPACE_PATH/fail-rollback" ]; then echo "rollback broke"; exit 1; fi
echo "started $GRAZING_WORKSPACE_ID""#,
    );
    let stop = fixture.script("stop.sh", "true");
    let extra = format!(
        "[[runtime.services]]\nname = \"health\"\nurl = \"{}\"",
        server.url
    );
    fixture.write_contract(&fixture.contract_with(&activate, &stop, &extra, ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    std::fs::write(fixture.workspace_a.join("fail-rollback"), "1").unwrap();
    manager
        .activate(fixture.activate_request("ws-b", &[]))
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Failed).await;
    assert_eq!(status.active.as_ref().unwrap().workspace_id, "ws-a");
    let error = status.last_error.unwrap();
    assert!(error.contains("rollback failed"));
}

#[tokio::test]
async fn rejects_concurrent_switches_and_stop_clears_state() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script("activate.sh", "sleep 0.5; echo started");
    let stop = fixture.script(
        "stop.sh",
        r#"echo stopped > "$GRAZING_WORKSPACE_PATH/stopped.txt""#,
    );
    let extra = format!(
        "[[runtime.services]]\nname = \"health\"\nurl = \"{}\"",
        server.url
    );
    fixture.write_contract(&fixture.contract_with(&activate, &stop, &extra, ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    let error = manager
        .activate(fixture.activate_request("ws-b", &[]))
        .await
        .unwrap_err();
    assert_eq!(error.code, "runtime_busy");
    assert_eq!(error.status.code(), 409);
    let error = manager
        .stop(RuntimeStopRequest {
            workspace: "ws-b".to_string(),
        })
        .await
        .unwrap_err();
    assert_eq!(error.code, "runtime_busy");
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    assert_eq!(status.active.as_ref().unwrap().workspace_id, "ws-a");
    manager
        .stop(RuntimeStopRequest {
            workspace: "ws-a".to_string(),
        })
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Stopped).await;
    assert!(status.active.is_none());
    assert!(fixture.workspace_a.join("stopped.txt").is_file());
}

#[tokio::test]
async fn stop_failure_clears_active_state() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script("activate.sh", "true");
    let stop = fixture.script("stop.sh", "exit 4");
    let extra = format!(
        "[[runtime.services]]\nname = \"health\"\nurl = \"{}\"",
        server.url
    );
    fixture.write_contract(&fixture.contract_with(&activate, &stop, &extra, ""));
    let manager = fixture.manager_default();
    manager
        .activate(fixture.activate_request("ws-a", &[]))
        .await
        .unwrap();
    wait_for(&manager, |phase| phase == RuntimePhase::Running).await;
    manager
        .stop(RuntimeStopRequest {
            workspace: "ws-a".to_string(),
        })
        .await
        .unwrap();
    let status = wait_for(&manager, |phase| phase == RuntimePhase::Failed).await;
    assert!(status.active.is_none());
    assert!(
        status
            .last_error
            .as_deref()
            .unwrap()
            .contains("stop failed")
    );
}
