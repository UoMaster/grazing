use super::support::*;
use grazing_schema::RuntimePhase;

#[tokio::test]
async fn restart_recovery_trusts_health_probe_over_file() {
    let fixture = Fixture::new();
    let server = TestServer::start();
    let activate = fixture.script("activate.sh", "true");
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
    drop(manager);
    let restarted = fixture.manager_default();
    let status = find_status(&restarted).await;
    assert_eq!(status.phase, RuntimePhase::Running);
    assert_eq!(status.active.as_ref().unwrap().workspace_id, "ws-a");
    server.set_healthy(false);
    let degraded_manager = fixture.manager_default();
    let status = find_status(&degraded_manager).await;
    assert_eq!(status.phase, RuntimePhase::Degraded);
    assert_eq!(status.services[0].healthy, Some(false));
    assert_eq!(status.active.as_ref().unwrap().workspace_id, "ws-a");
    let persisted: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&fixture.store).unwrap()).unwrap();
    assert!(persisted["projects"].is_object());
    let _ = fixture.workspace_b.clone();
}
