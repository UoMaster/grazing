use super::super::contract::{DEFAULT_COMMAND_TIMEOUT, DEFAULT_HEALTH_TIMEOUT, parse_contract};

#[test]
fn parses_a_complete_contract() {
    let text = r#"
[runtime]
activate = "./scripts/activate.sh"
stop = "./scripts/stop.sh"
verify = "./scripts/verify.sh"
health_timeout = 7
command_timeout = 42

[[runtime.services]]
name = "web"
url = "http://127.0.0.1:5173"

[[runtime.services]]
name = "api"
url = "https://127.0.0.1:8443/health"

[[runtime.params]]
name = "webid"
label = "Web ID"
default = "default"

[[runtime.params]]
name = "mode"
"#;
    let contract = parse_contract(text).unwrap();
    assert_eq!(contract.activate, "./scripts/activate.sh");
    assert_eq!(contract.stop, "./scripts/stop.sh");
    assert_eq!(contract.verify.as_deref(), Some("./scripts/verify.sh"));
    assert_eq!(contract.health_timeout, 7);
    assert_eq!(contract.command_timeout, 42);
    assert_eq!(contract.services.len(), 2);
    assert_eq!(contract.services[0].name, "web");
    assert_eq!(contract.services[1].url, "https://127.0.0.1:8443/health");
    assert_eq!(contract.params.len(), 2);
    assert_eq!(contract.params[0].display_label(), "Web ID");
    assert_eq!(contract.params[0].default_value(), "default");
    assert_eq!(contract.params[1].display_label(), "mode");
    assert_eq!(contract.params[1].default_value(), "");
    assert_eq!(contract.params[0].env_name(), "GRAZING_PARAM_WEBID");
}

#[test]
fn defaults_timeouts_and_optional_fields() {
    let text = r#"
[runtime]
activate = "true"
stop = "true"
"#;
    let contract = parse_contract(text).unwrap();
    assert_eq!(contract.health_timeout, DEFAULT_HEALTH_TIMEOUT);
    assert_eq!(contract.command_timeout, DEFAULT_COMMAND_TIMEOUT);
    assert!(contract.verify.is_none());
    assert!(contract.services.is_empty());
    assert!(contract.params.is_empty());
}

#[test]
fn rejects_invalid_contracts() {
    assert!(parse_contract("").is_err());
    assert!(parse_contract("[runtime]\nactivate = \"true\"\n").is_err());
    assert!(parse_contract("[runtime]\nactivate = \"\"\nstop = \"true\"\n").is_err());
    assert!(
        parse_contract("[runtime]\nactivate = \"true\"\nstop = \"true\"\nhealth_timeout = 0\n")
            .is_err()
    );
    assert!(parse_contract(
        "[runtime]\nactivate = \"true\"\nstop = \"true\"\n[[runtime.services]]\nname = \"web\"\nurl = \"localhost:3000\"\n"
    )
    .is_err());
    assert!(parse_contract(
        "[runtime]\nactivate = \"true\"\nstop = \"true\"\n[[runtime.services]]\nname = \"web\"\nurl = \"http://a\"\n[[runtime.services]]\nname = \"web\"\nurl = \"http://b\"\n"
    )
    .is_err());
    assert!(parse_contract(
        "[runtime]\nactivate = \"true\"\nstop = \"true\"\n[[runtime.params]]\nname = \"bad-name\"\n"
    )
    .is_err());
    assert!(parse_contract(
        "[runtime]\nactivate = \"true\"\nstop = \"true\"\n[[runtime.params]]\nname = \"webid\"\n[[runtime.params]]\nname = \"webid\"\n"
    )
    .is_err());
}

#[test]
fn reads_missing_and_invalid_files() {
    let directory = tempfile::tempdir().unwrap();
    assert!(matches!(
        super::super::contract::read_contract(directory.path()),
        super::super::contract::ContractState::Missing
    ));
    let grazing = directory.path().join(".grazing");
    std::fs::create_dir_all(&grazing).unwrap();
    std::fs::write(
        grazing.join("runtime.toml"),
        "[runtime]\nactivate = \"true\"\n",
    )
    .unwrap();
    assert!(matches!(
        super::super::contract::read_contract(directory.path()),
        super::super::contract::ContractState::Invalid(_)
    ));
}
