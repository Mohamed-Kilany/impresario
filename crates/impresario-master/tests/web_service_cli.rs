//! Persistent web console service and installer integration tests.
//!
//! These run the real binary with a temporary `IMPRESARIO_HOME` and never
//! touch the user's PATH, launchers or autostart hooks.

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

fn run(home: &Path, workspace: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_impresario"))
        .env("IMPRESARIO_HOME", home)
        .env("IMPRESARIO_NO_PATH_INSTALL", "1")
        .arg("--workspace")
        .arg(workspace)
        .args(args)
        .output()
        .expect("impresario runs")
}

fn text(output: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

struct ServiceGuard {
    home: PathBuf,
    workspace: PathBuf,
}

impl Drop for ServiceGuard {
    fn drop(&mut self) {
        let _ = run(&self.home, &self.workspace, &["web-service", "stop"]);
    }
}

fn http_get(port: u16, path: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let request =
        format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).expect("write");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read");
    response
}

#[test]
fn web_service_starts_answers_health_and_stops() {
    let temp = tempfile::tempdir().expect("tempdir");
    let home = temp.path().join("home");
    let workspace = temp.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let _guard = ServiceGuard {
        home: home.clone(),
        workspace: workspace.clone(),
    };

    let started = run(&home, &workspace, &["web-service", "start", "--port", "0"]);
    let (stdout, stderr) = text(&started);
    assert!(started.status.success(), "stdout={stdout}\nstderr={stderr}");
    assert!(
        stdout.contains("web console started at http://127.0.0.1:"),
        "{stdout}"
    );

    let state_path = home.join("service/web.json");
    let state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&state_path).expect("state"))
            .expect("state json");
    let port = state["port"].as_u64().expect("port") as u16;
    assert_ne!(port, 0);
    assert!(state["pid"].as_u64().is_some_and(|pid| pid > 0));

    let health = http_get(port, "/healthz");
    assert!(
        health.starts_with("HTTP/1.1 200"),
        "health check must return 200"
    );
    assert!(
        health.contains("\"status\":\"ok\""),
        "health check must report ok"
    );
    let meta = http_get(port, "/api/meta");
    assert!(
        meta.contains("\"product\":\"impresario\""),
        "meta must report impresario"
    );

    let status = run(&home, &workspace, &["web-service", "status", "--json"]);
    let (stdout, stderr) = text(&status);
    assert!(status.status.success(), "stderr={stderr}");
    let status_json: serde_json::Value = serde_json::from_str(&stdout).expect("status json");
    assert_eq!(status_json["running"], serde_json::json!(true));
    assert_eq!(status_json["state"]["port"], serde_json::json!(port));

    // Starting again is idempotent and keeps the same process.
    let again = run(&home, &workspace, &["web-service", "start", "--port", "0"]);
    let (stdout, stderr) = text(&again);
    assert!(again.status.success(), "stderr={stderr}");
    assert!(stdout.contains("already running"), "{stdout}");

    let stopped = run(&home, &workspace, &["web-service", "stop"]);
    let (stdout, stderr) = text(&stopped);
    assert!(stopped.status.success(), "stderr={stderr}");
    assert!(stdout.contains("web console stopped"), "{stdout}");
    assert!(!state_path.exists());

    let after = run(&home, &workspace, &["web-service", "status", "--json"]);
    let (stdout, _) = text(&after);
    let after_json: serde_json::Value = serde_json::from_str(&stdout).expect("status json");
    assert_eq!(after_json["running"], serde_json::json!(false));
}

#[test]
fn install_copies_payload_without_touching_user_data_or_starting_service() {
    let temp = tempfile::tempdir().expect("tempdir");
    let home = temp.path().join("home");
    let workspace = temp.path().join("workspace");
    let payload = temp.path().join("payload");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(home.join("keys")).expect("home keys");
    std::fs::write(home.join("config.yaml"), "project: keep-me\n").expect("config");
    std::fs::write(home.join("keys/secret.txt"), "keep").expect("key");

    let files = [
        "bin/impresario.exe",
        "bin/impresario-connector.exe",
        "agents/android/agent/build/outputs/apk/debug/agent-debug.apk",
        "agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk",
        "agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk",
        "fixtures/tv-stub/build/stub.ipk",
        "fixtures/tv-stub/build/stub.wgt",
        "fixtures/web/index.html",
        "sdk/web/impresario-hook.js",
        "apple/products/tvos/host.app/Info.plist",
        "apple/products/tvos/runner.app/Info.plist",
        "apple/products/tvos/stub.app/Info.plist",
        "apple/products/ios/host.app/Info.plist",
        "apple/products/ios/runner.app/Info.plist",
        "apple/products/ios/stub.app/Info.plist",
    ];
    for relative in files {
        let path = payload.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("payload dir");
        }
        std::fs::write(&path, b"payload").expect("payload file");
    }

    let installed = run(
        &home,
        &workspace,
        &[
            "install",
            "--from",
            payload.to_str().expect("payload path"),
            "--no-start",
            "--no-launchers",
            "--json",
        ],
    );
    let (stdout, stderr) = text(&installed);
    assert!(
        installed.status.success(),
        "stdout={stdout}\nstderr={stderr}"
    );
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("install json");
    assert_eq!(report["exit_code"], serde_json::json!(0));
    assert_eq!(report["service"], serde_json::Value::Null);
    assert_eq!(report["autostart"], serde_json::Value::Null);
    assert!(report["copied_files"]
        .as_u64()
        .is_some_and(|count| count >= 15));
    assert_eq!(report["launchers"], serde_json::json!([]));

    for relative in files {
        assert!(
            home.join(relative).is_file(),
            "missing installed payload file {relative}"
        );
    }
    assert!(home.join("stub-tests/plays/stub.play").is_file());
    assert_eq!(
        std::fs::read_to_string(home.join("config.yaml")).expect("config"),
        "project: keep-me\n"
    );
    assert_eq!(
        std::fs::read_to_string(home.join("keys/secret.txt")).expect("key"),
        "keep"
    );
    // The placeholder Apple bundles are reported honestly, not hidden.
    let warnings = report["warnings"].as_array().expect("warnings");
    assert!(warnings.iter().any(|warning| warning
        .as_str()
        .is_some_and(|text| text.contains("Apple product set"))));
}

#[test]
fn bare_cli_remains_script_safe_and_accepts_legacy_flags() {
    let temp = tempfile::tempdir().expect("tempdir");
    let home = temp.path().join("home");
    let workspace = temp.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    for flag in ["--no-tui", "--plain"] {
        let output = run(&home, &workspace, &[flag]);
        let (stdout, stderr) = text(&output);
        assert!(output.status.success(), "stderr={stderr}");
        assert!(stdout.contains("impresario"), "{stdout}");
        assert!(stdout.contains("ui          plain output"), "{stdout}");
        assert!(stdout.contains("console     impresario web"), "{stdout}");
    }
    let help = run(&home, &workspace, &["--help"]);
    let (stdout, _) = text(&help);
    assert!(stdout.contains("web-service"), "{stdout}");
    assert!(stdout.contains("install"), "{stdout}");
}
