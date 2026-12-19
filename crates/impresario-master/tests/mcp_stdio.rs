//! The MCP server, end to end: a spawned `impresario mcp` child speaking
//! newline-delimited JSON-RPC on stdio, a `MockAgent` standing in for the
//! device, and the full author → validate → check → run → debug loop
//! (decision I-80).
//!
//! Every stdout line of the child must parse as one JSON-RPC message: the
//! stdout channel is protocol-only, and a stray `println!` anywhere in the
//! stack fails the test.

mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use impresario_clients::testing::MockAgentBuilder;
use impresario_core::command::WireErrorCode;
use serde_json::{json, Value};

use common::{write_workspace, TestAgent, PLAY_BASIC};

const TIMEOUT: Duration = Duration::from_secs(120);

/// A spawned MCP server plus a line reader; raw (non-JSON) stdout lines are
/// kept so the test can prove the channel stayed clean.
struct Mcp {
    child: Child,
    stdin: ChildStdin,
    responses: Receiver<Value>,
    raw: Arc<Mutex<Vec<String>>>,
    strays: Vec<Value>,
}

impl Mcp {
    fn spawn(workspace: &Path) -> Self {
        Self::spawn_with_home(workspace, None)
    }

    fn spawn_with_home(workspace: &Path, home: Option<&Path>) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_impresario"));
        command
            .arg("--workspace")
            .arg(workspace)
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(home) = home {
            command.env("IMPRESARIO_HOME", home);
        }
        let mut child = command.spawn().expect("spawn impresario mcp");
        let stdin = child.stdin.take().expect("child stdin");
        let stdout = child.stdout.take().expect("child stdout");
        let (tx, responses) = mpsc::channel();
        let raw = Arc::new(Mutex::new(Vec::new()));
        let raw_reader = Arc::clone(&raw);
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                match serde_json::from_str::<Value>(&line) {
                    Ok(message) => {
                        if tx.send(message).is_err() {
                            break;
                        }
                    }
                    Err(_) => raw_reader.lock().expect("raw lock").push(line),
                }
            }
        });
        Self {
            child,
            stdin,
            responses,
            raw,
            strays: Vec::new(),
        }
    }

    fn send(&mut self, message: Value) {
        self.send_raw(&serde_json::to_string(&message).expect("serialize message"));
    }

    fn send_raw(&mut self, line: &str) {
        self.stdin.write_all(line.as_bytes()).expect("write line");
        self.stdin.write_all(b"\n").expect("write newline");
        self.stdin.flush().expect("flush");
    }

    fn notify(&mut self, method: &str) {
        self.send(json!({ "jsonrpc": "2.0", "method": method }));
    }

    fn request(&mut self, id: i64, method: &str, params: Value) -> Value {
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        self.await_response(id)
    }

    fn tools_call(&mut self, id: i64, name: &str, arguments: Value) -> Value {
        self.request(
            id,
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        )
    }

    /// Like [`Self::tools_call`], but attaches `_meta` (modern requests).
    fn tools_call_meta(&mut self, id: i64, name: &str, arguments: Value, meta: Value) -> Value {
        self.request(
            id,
            "tools/call",
            json!({ "name": name, "arguments": arguments, "_meta": meta }),
        )
    }

    fn await_response(&mut self, id: i64) -> Value {
        loop {
            if let Some(index) = self
                .strays
                .iter()
                .position(|value| value.get("id").and_then(Value::as_i64) == Some(id))
            {
                return self.strays.remove(index);
            }
            let value = self
                .responses
                .recv_timeout(TIMEOUT)
                .expect("a JSON-RPC response");
            if value.get("id").and_then(Value::as_i64) == Some(id) {
                return value;
            }
            self.strays.push(value);
        }
    }

    fn recv_next(&mut self) -> Value {
        self.responses
            .recv_timeout(TIMEOUT)
            .expect("a JSON-RPC response")
    }

    /// The protocol channel carried nothing but JSON-RPC.
    fn assert_clean(&self) {
        let raw = self.raw.lock().expect("raw lock");
        assert!(raw.is_empty(), "non-JSON lines on stdout: {raw:?}");
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn result_of(response: &Value) -> &Value {
    assert!(
        response.get("error").is_none(),
        "unexpected JSON-RPC error: {response}"
    );
    response
        .get("result")
        .unwrap_or_else(|| panic!("missing result: {response}"))
}

fn structured(response: &Value) -> Value {
    result_of(response)
        .get("structuredContent")
        .unwrap_or_else(|| panic!("missing structuredContent: {response}"))
        .clone()
}

fn content_of(response: &Value) -> Vec<Value> {
    result_of(response)
        .get("content")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("missing content: {response}"))
        .clone()
}

#[test]
fn legacy_handshake_runs_and_reads_artifacts() {
    let agent = TestAgent::start(MockAgentBuilder::new());
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(
        temp.path(),
        "",
        &[("d1".to_string(), agent.address.clone())],
        &[("basic.play", PLAY_BASIC)],
    );
    let mut mcp = Mcp::spawn(temp.path());

    // Handshake era: `initialize` negotiates the client's revision.
    let initialize = mcp.request(
        1,
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "impresario-tests", "version": "0" },
        }),
    );
    let result = result_of(&initialize);
    assert_eq!(
        result.get("protocolVersion").and_then(Value::as_str),
        Some("2025-06-18")
    );
    assert_eq!(
        result
            .get("serverInfo")
            .and_then(|info| info.get("name"))
            .and_then(Value::as_str),
        Some("impresario")
    );
    assert!(result
        .get("capabilities")
        .and_then(|caps| caps.get("tools"))
        .is_some());
    assert!(result.get("instructions").and_then(Value::as_str).is_some());
    mcp.notify("notifications/initialized");

    // Legacy ping exists; legacy results carry no `resultType`.
    let ping = mcp.request(2, "ping", json!({}));
    assert_eq!(result_of(&ping), &json!({}));
    assert!(result.get("resultType").is_none());

    // The tool surface is complete.
    let tools = result_of(&mcp.request(3, "tools/list", json!({}))).clone();
    let names: Vec<&str> = tools
        .get("tools")
        .and_then(Value::as_array)
        .expect("tools array")
        .iter()
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .collect();
    for expected in [
        "impresario_workspace_info",
        "impresario_tags_list",
        "impresario_validate",
        "impresario_devices_list",
        "impresario_devices_check",
        "impresario_probe_inspect",
        "impresario_run",
        "impresario_report_get",
        "impresario_artifacts_list",
        "impresario_artifact_get",
        "impresario_jobs_list",
        "impresario_jobs_get",
        "impresario_service_status",
        "impresario_schedules_list",
        "impresario_schedule_add",
        "impresario_schedule_remove",
        "impresario_schedule_run_now",
        "impresario_watchers_list",
        "impresario_watcher_start",
        "impresario_watcher_stop",
        "impresario_watcher_dumps",
    ] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }

    // workspace_info reports the device, its support matrix and the files.
    let info = structured(&mcp.tools_call(4, "impresario_workspace_info", json!({})));
    assert_eq!(info["devices"][0]["name"], json!("d1"));
    assert_eq!(info["devices"][0]["platform"], json!("web"));
    assert_eq!(
        info["devices"][0]["support"]["actions"]["click"],
        json!("✅")
    );
    assert_eq!(info["scenes"][0]["name"], json!("TestScreen"));
    assert_eq!(info["plays"][0]["name"], json!("Basic"));
    assert_eq!(info["plays"][0]["acts"][0]["name"], json!("Pass"));

    // validate
    let validate = structured(&mcp.tools_call(5, "impresario_validate", json!({})));
    assert_eq!(validate["ok"], json!(true));
    assert_eq!(validate["errors"], json!(0));

    // devices_check reaches the mock through the real transport stack.
    let check =
        structured(&mcp.tools_call(6, "impresario_devices_check", json!({ "devices": ["d1"] })));
    assert_eq!(check["ok"], json!(true));
    assert_eq!(
        check["devices"][0]["device_info"]["model"],
        json!("Mock Device")
    );

    // probe_inspect executes one live probe through the same executor.
    let probe = structured(&mcp.tools_call(
        60,
        "impresario_probe_inspect",
        json!({
            "kind": "showing",
            "device": "d1",
            "piece": "TestScreen.A",
        }),
    ));
    assert_eq!(probe["kind"], json!("showing"));
    assert_eq!(probe["verdict"], json!("pass"));
    assert_eq!(probe["exit_code"], json!(0));
    assert_eq!(probe["verdicts"][0]["claim"], json!("showing=present"));
    let probe_dir = PathBuf::from(probe["run_dir"].as_str().expect("probe run_dir string"));
    assert!(probe_dir.join("report.json").is_file());
    assert!(probe_dir.join("evidence.json").is_file());

    let probe_artifacts = structured(&mcp.tools_call(
        61,
        "impresario_artifacts_list",
        json!({ "run_id": probe["run_id"] }),
    ));
    let evidence = probe_artifacts["artifacts"]
        .as_array()
        .expect("artifacts array")
        .iter()
        .find(|artifact| artifact["path"] == json!("evidence.json"))
        .expect("evidence artifact");
    assert_eq!(evidence["kind"], json!("evidence"));
    let bundle = mcp.tools_call(
        62,
        "impresario_artifact_get",
        json!({ "run_id": probe["run_id"], "path": "evidence.json" }),
    );
    let bundle_text = content_of(&bundle);
    let bundle: Value = serde_json::from_str(bundle_text[0]["text"].as_str().expect("text"))
        .expect("evidence.json parses");
    assert_eq!(bundle["kind"], json!("showing"));
    assert_eq!(bundle["result"]["verdicts"][0]["verdict"], json!("pass"));

    // run — the play goes by the bare name `workspace_info` reports.
    let run = structured(&mcp.tools_call(
        7,
        "impresario_run",
        json!({ "devices": ["d1"], "plays": ["basic.play"] }),
    ));
    assert_eq!(run["exit_code"], json!(0));
    assert_eq!(run["status"], json!("passed"));
    assert_eq!(run["summary"]["acts_passed"], json!(1));
    let run_dir = PathBuf::from(run["run_dir"].as_str().expect("run_dir string"));
    assert!(run_dir.join("report.json").is_file());
    assert!(run_dir.join("junit.xml").is_file());

    // report_get returns the full Appendix-B document. The probe above wrote a
    // second run in the same second, so name the run explicitly instead of
    // relying on newest-first ordering within a timestamp.
    let report = structured(&mcp.tools_call(
        8,
        "impresario_report_get",
        json!({ "run_id": run["run_id"] }),
    ));
    assert_eq!(report["report"]["status"], json!("passed"));
    assert_eq!(report["report"]["run_id"], run["run_id"]);

    // artifacts_list / artifact_get (text)
    let listed = structured(&mcp.tools_call(
        9,
        "impresario_artifacts_list",
        json!({ "run_id": run["run_id"] }),
    ));
    let paths: Vec<&str> = listed["artifacts"]
        .as_array()
        .expect("artifacts array")
        .iter()
        .filter_map(|artifact| artifact["path"].as_str())
        .collect();
    assert!(paths.contains(&"report.json"), "paths: {paths:?}");
    let artifact = mcp.tools_call(
        10,
        "impresario_artifact_get",
        json!({ "path": "report.json", "run_id": run["run_id"] }),
    );
    let content = content_of(&artifact);
    assert_eq!(content[0]["type"], json!("text"));
    let parsed: Value =
        serde_json::from_str(content[0]["text"].as_str().expect("text")).expect("report parses");
    assert_eq!(parsed["run_id"], run["run_id"]);

    // Escaping the run directory is a tool error, not a protocol error.
    let escape = mcp.tools_call(
        11,
        "impresario_artifact_get",
        json!({ "path": "../impresario.config" }),
    );
    assert_eq!(result_of(&escape)["isError"], json!(true));

    // An unknown tool is invalid params at the protocol level.
    let unknown = mcp.tools_call(12, "impresario_nope", json!({}));
    assert_eq!(unknown["error"]["code"], json!(-32602));

    mcp.assert_clean();
}

#[test]
fn modern_discover_protocol_errors_and_diagnostics() {
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(
        temp.path(),
        "",
        &[("d1".to_string(), "127.0.0.1:1".to_string())],
        &[],
    );
    let mut mcp = Mcp::spawn(temp.path());
    let meta = json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": "2026-07-28" } });

    // 2026-07-28 clients discover the server without a handshake.
    let discover = mcp.request(1, "server/discover", meta.clone());
    let result = result_of(&discover);
    assert_eq!(result["resultType"], json!("complete"));
    assert_eq!(result["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(
        result["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        json!("impresario")
    );

    // Modern requests are served statelessly and results are tagged.
    let info = result_of(&mcp.tools_call_meta(
        2,
        "impresario_workspace_info",
        json!({}),
        meta["_meta"].clone(),
    ))
    .clone();
    assert_eq!(info["resultType"], json!("complete"));
    assert!(info.get("structuredContent").is_some());

    // `ping` and `initialize` were removed in 2026-07-28.
    let ping = mcp.request(3, "ping", meta.clone());
    assert_eq!(ping["error"]["code"], json!(-32601));
    let initialize = mcp.request(4, "initialize", meta.clone());
    assert_eq!(initialize["error"]["code"], json!(-32601));

    // A declared version the server does not speak -> -32022.
    let bad_version = mcp.request(
        5,
        "tools/list",
        json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": "1900-01-01" } }),
    );
    assert_eq!(bad_version["error"]["code"], json!(-32022));
    assert_eq!(
        bad_version["error"]["data"]["supported"],
        json!(["2026-07-28"])
    );

    // Unknown method.
    let unknown = mcp.request(6, "tools/nope", json!({}));
    assert_eq!(unknown["error"]["code"], json!(-32601));

    // Malformed line -> parse error with a null id.
    mcp.send_raw("{not json");
    let parse = mcp.recv_next();
    assert_eq!(parse["error"]["code"], json!(-32700));
    assert_eq!(parse["id"], json!(null));

    // Broken plays come back as diagnostics with stable codes.
    std::fs::write(
        temp.path().join("plays/broken.play"),
        "Play: Broken\n\nAct: Broken\n    Perform: Missing\n",
    )
    .expect("write broken play");
    let broken = structured(&mcp.tools_call_meta(
        7,
        "impresario_validate",
        json!({ "paths": ["plays/broken.play"] }),
        meta["_meta"].clone(),
    ));
    assert_eq!(broken["ok"], json!(false));
    assert!(broken["errors"].as_u64().unwrap_or(0) >= 1);
    let codes: Vec<&str> = broken["diagnostics"]
        .as_array()
        .expect("diagnostics array")
        .iter()
        .filter_map(|diagnostic| diagnostic["code"].as_str())
        .collect();
    assert!(
        codes.iter().any(|code| code.starts_with("IMP-DSL")),
        "codes: {codes:?}"
    );

    // A run refusal carries its diagnostics, not just a count: a bare play
    // name that does not exist is reported by name.
    let refused = mcp.tools_call_meta(
        99,
        "impresario_run",
        json!({ "plays": ["nope.play"], "devices": ["d1"] }),
        meta["_meta"].clone(),
    );
    assert_eq!(result_of(&refused)["isError"], json!(true));
    let refusal = content_of(&refused);
    let refusal_text = refusal[0]["text"].as_str().expect("refusal text");
    assert!(
        refusal_text.contains("nope.play") && refusal_text.contains("is not a file"),
        "refusal text: {refusal_text}"
    );

    // Resources: the DSL reference is embedded in the binary.
    let resources = result_of(&mcp.request(8, "resources/list", json!({}))).clone();
    let uris: Vec<&str> = resources["resources"]
        .as_array()
        .expect("resources array")
        .iter()
        .filter_map(|resource| resource["uri"].as_str())
        .collect();
    assert!(uris.contains(&"impresario://docs/dsl"), "uris: {uris:?}");
    assert!(uris.contains(&"impresario://docs/scheduling"));
    assert!(uris.contains(&"impresario://docs/web"));
    assert!(uris.contains(&"impresario://workspace/info"));
    let read = result_of(&mcp.request(
        9,
        "resources/read",
        json!({ "uri": "impresario://docs/dsl" }),
    ))
    .clone();
    let text = read["contents"][0]["text"].as_str().expect("doc text");
    assert!(text.len() > 1000, "dsl doc looks wrong");
    assert!(text.contains("Scene:"), "dsl doc looks wrong");

    let scheduling = result_of(&mcp.request(
        10,
        "resources/read",
        json!({ "uri": "impresario://docs/scheduling" }),
    ))
    .clone();
    let scheduling = scheduling["contents"][0]["text"]
        .as_str()
        .expect("scheduling doc text");
    assert!(scheduling.contains("notifications:"));
    assert!(scheduling.contains("impresario_watcher_dumps"));

    let web = result_of(&mcp.request(
        12,
        "resources/read",
        json!({ "uri": "impresario://docs/web" }),
    ))
    .clone();
    let web = web["contents"][0]["text"].as_str().expect("web doc text");
    assert!(web.contains("impresario web"));
    assert!(web.contains("/api/actions/"));

    let missing = mcp.request(11, "resources/read", json!({ "uri": "impresario://nope" }));
    assert_eq!(missing["error"]["code"], json!(-32602));

    mcp.assert_clean();
}

#[test]
fn resident_tools_join_state_and_edit_config_layers() {
    let agent = TestAgent::start(MockAgentBuilder::new());
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(
        temp.path(),
        "schedules:\n  - name: nightly\n    when: { kind: daily, at: \"02:30\" }\n    run: { plays: [basic.play] }\nwatchers:\n  - name: soak\n    run: { plays: [basic.play] }\n",
        &[("d1".to_string(), agent.address.clone())],
        &[("basic.play", PLAY_BASIC)],
    );
    std::fs::create_dir_all(temp.path().join("reports/watch/soak/20261106-120000"))
        .expect("dump directory");
    std::fs::write(
        temp.path()
            .join("reports/watch/soak/20261106-120000/dump.json"),
        "{\"requested\":[\"report\"]}\n",
    )
    .expect("dump.json");

    let mut mcp = Mcp::spawn(temp.path());

    let status = structured(&mcp.tools_call(1, "impresario_service_status", json!({})));
    assert_eq!(status["running"], json!(false));
    assert_eq!(status["client_version"], json!(env!("CARGO_PKG_VERSION")));
    assert_eq!(status["restart_required"], json!(false));
    assert_eq!(status["heartbeat_stale"], json!(false));
    assert_eq!(status["schedules"][0]["name"], json!("nightly"));
    assert_eq!(status["watchers"][0]["name"], json!("soak"));
    assert_eq!(status["watchers"][0]["lease"], json!("gap"));
    let next = status["schedules"][0]["next_fire"]
        .as_str()
        .expect("next fire");
    assert!(next.contains("02:30"), "next fire: {next}");

    let schedules = structured(&mcp.tools_call(2, "impresario_schedules_list", json!({})));
    assert_eq!(schedules["schedules"].as_array().expect("array").len(), 1);
    let watchers = structured(&mcp.tools_call(3, "impresario_watchers_list", json!({})));
    assert_eq!(watchers["watchers"][0]["name"], json!("soak"));
    assert_eq!(watchers["watchers"][0]["lease"], json!("gap"));

    let added = structured(&mcp.tools_call(
        4,
        "impresario_schedule_add",
        json!({
            "name": "morning",
            "schedule": {
                "when": { "kind": "daily", "at": "09:00" },
                "run": { "plays": ["basic.play"] }
            }
        }),
    ));
    assert_eq!(added["schedule"]["name"], json!("morning"));
    let duplicate = mcp.tools_call(
        5,
        "impresario_schedule_add",
        json!({
            "name": "morning",
            "schedule": { "when": { "kind": "daily", "at": "10:00" } }
        }),
    );
    assert_eq!(result_of(&duplicate)["isError"], json!(true));
    let mismatched = mcp.tools_call(
        6,
        "impresario_schedule_add",
        json!({ "name": "bad", "schedule": { "when": { "kind": "daily", "at": "10:00" }, "name": "other" } }),
    );
    assert_eq!(result_of(&mismatched)["isError"], json!(true));

    let listed = structured(&mcp.tools_call(7, "impresario_schedules_list", json!({})));
    assert_eq!(listed["schedules"].as_array().expect("array").len(), 2);
    let removed = structured(&mcp.tools_call(
        8,
        "impresario_schedule_remove",
        json!({ "name": "morning" }),
    ));
    assert_eq!(removed["removed"], json!("morning"));
    let missing = mcp.tools_call(
        9,
        "impresario_schedule_remove",
        json!({ "name": "morning", "layer": "global" }),
    );
    assert_eq!(result_of(&missing)["isError"], json!(true));

    let stopped =
        structured(&mcp.tools_call(10, "impresario_watcher_stop", json!({ "name": "soak" })));
    assert_eq!(stopped["enabled"], json!(false));
    let started =
        structured(&mcp.tools_call(11, "impresario_watcher_start", json!({ "name": "soak" })));
    assert_eq!(started["enabled"], json!(true));

    let dumps =
        structured(&mcp.tools_call(12, "impresario_watcher_dumps", json!({ "name": "soak" })));
    assert_eq!(dumps["dumps"][0]["name"], json!("20261106-120000"));
    assert_eq!(
        dumps["dumps"][0]["path"],
        json!("reports/watch/soak/20261106-120000")
    );

    let run = structured(&mcp.tools_call(
        13,
        "impresario_schedule_run_now",
        json!({ "name": "nightly" }),
    ));
    assert_eq!(run["exit_code"], json!(0));
    assert_eq!(run["status"], json!("passed"));

    // Watcher failure dumps are readable with watcher + dump, never by path.
    let dump_list = structured(&mcp.tools_call(
        14,
        "impresario_artifacts_list",
        json!({ "watcher": "soak", "dump": "20261106-120000" }),
    ));
    let dump_paths: Vec<&str> = dump_list["artifacts"]
        .as_array()
        .expect("dump artifacts")
        .iter()
        .filter_map(|artifact| artifact["path"].as_str())
        .collect();
    assert_eq!(dump_paths, vec!["dump.json"]);
    let dump_file = mcp.tools_call(
        15,
        "impresario_artifact_get",
        json!({ "watcher": "soak", "dump": "20261106-120000", "path": "dump.json" }),
    );
    assert_eq!(content_of(&dump_file)[0]["type"], json!("text"));
    assert_eq!(
        content_of(&dump_file)[0]["text"],
        json!("{\"requested\":[\"report\"]}\n")
    );

    let partial = mcp.tools_call(
        16,
        "impresario_artifacts_list",
        json!({ "watcher": "soak" }),
    );
    assert_eq!(result_of(&partial)["isError"], json!(true));
    let mixed = mcp.tools_call(
        17,
        "impresario_artifacts_list",
        json!({ "run_id": "any", "watcher": "soak", "dump": "20261106-120000" }),
    );
    assert_eq!(result_of(&mixed)["isError"], json!(true));

    mcp.assert_clean();
}

#[test]
fn tags_jobs_and_probes_resource_are_available() {
    const TAGGED_PLAY: &str = r#"Play: Tagged
Tags: smoke, auth

Act: Pass
Tags: smoke
    Perform: Basic
"#;
    const TAGGED_THEATRE: &str = r#"Theatre: Tagged
Tags: nightly

Stage: Curtain
    Tags: smoke
    Scene: TestScreen
        Check: A
"#;
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(temp.path(), "", &[], &[("tagged.play", TAGGED_PLAY)]);
    std::fs::write(temp.path().join("theatres/tagged.theatre"), TAGGED_THEATRE)
        .expect("write tagged theatre");

    let home = common::test_home();
    let passed_id = "20261109-120000-mcp-tags-passed";
    let running_id = "20261109-120000-mcp-tags-running";
    for (id, status, pid) in [
        (passed_id, "passed", Value::Null),
        (running_id, "running", json!(std::process::id())),
    ] {
        let dir = home.join("jobs").join(id);
        std::fs::create_dir_all(&dir).expect("job dir");
        let finished = status == "passed";
        let record = json!({
            "schema_version": 1,
            "id": id,
            "status": status,
            "detached": true,
            "created_at": "2026-11-09T12:00:00Z",
            "started_at": "2026-11-09T12:00:01Z",
            "finished_at": if finished { json!("2026-11-09T12:00:02Z") } else { Value::Null },
            "duration_ms": if finished { json!(1000) } else { Value::Null },
            "exit_code": if finished { json!(0) } else { Value::Null },
            "workspace": "mcp-tags",
            "devices": ["d1"],
            "plays": ["tagged.play"],
            "label": "1 play(s) x 1 device(s)",
            "pid": pid,
            "queue_position": Value::Null,
            "run_dir": "reports/20261109-120000-mcp-tags",
            "message": Value::Null,
        });
        std::fs::write(
            dir.join("job.json"),
            serde_json::to_string(&record).expect("serialize job"),
        )
        .expect("write job");
    }

    let mut mcp = Mcp::spawn(temp.path());

    // Tags across plays, acts, theatres and stages, with workspace-relative files.
    let tags = structured(&mcp.tools_call(1, "impresario_tags_list", json!({})));
    let by_tag = |name: &str| {
        tags["tags"]
            .as_array()
            .expect("tags array")
            .iter()
            .find(|tag| tag["tag"] == json!(name))
            .unwrap_or_else(|| panic!("missing tag {name}: {tags}"))
            .clone()
    };
    let smoke = by_tag("smoke");
    assert_eq!(smoke["count"], json!(3));
    let files: Vec<&str> = smoke["files"]
        .as_array()
        .expect("files array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(files.contains(&"plays/tagged.play"), "files: {files:?}");
    assert!(
        files.contains(&"theatres/tagged.theatre"),
        "files: {files:?}"
    );
    let usages: Vec<&str> = smoke["usages"]
        .as_array()
        .expect("usages array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(usages.contains(&"play Tagged"), "usages: {usages:?}");
    assert!(usages.contains(&"act Tagged / Pass"), "usages: {usages:?}");
    assert!(
        usages.contains(&"stage Tagged.Curtain"),
        "usages: {usages:?}"
    );
    assert_eq!(by_tag("auth")["count"], json!(1));
    assert_eq!(by_tag("nightly")["count"], json!(1));
    assert_eq!(tags["diagnostics"], json!([]));

    // Active-only is the default; all: true includes the finished job.
    let active = structured(&mcp.tools_call(2, "impresario_jobs_list", json!({})));
    let active_ids: Vec<&str> = active["jobs"]
        .as_array()
        .expect("jobs array")
        .iter()
        .filter_map(|job| job["id"].as_str())
        .collect();
    assert!(
        active_ids.contains(&running_id),
        "active jobs: {active_ids:?}"
    );
    assert!(
        !active_ids.contains(&passed_id),
        "finished job leaked into the active list: {active_ids:?}"
    );

    let all = structured(&mcp.tools_call(
        3,
        "impresario_jobs_list",
        json!({ "all": true, "limit": 1 }),
    ));
    assert_eq!(all["returned"], json!(1));
    assert!(
        all["total"].as_u64().unwrap_or(0) >= 2,
        "total: {}",
        all["total"]
    );

    let job = structured(&mcp.tools_call(4, "impresario_jobs_get", json!({ "id": passed_id })));
    assert_eq!(job["job"]["id"], json!(passed_id));
    assert_eq!(job["job"]["status"], json!("passed"));
    assert_eq!(job["report_copy"], json!(false));

    let missing = mcp.tools_call(
        5,
        "impresario_jobs_get",
        json!({ "id": "20261109-120000-no-such-job" }),
    );
    assert_eq!(result_of(&missing)["isError"], json!(true));
    let text = content_of(&missing)[0]["text"]
        .as_str()
        .expect("error text")
        .to_string();
    assert!(text.contains("unknown job"), "error text: {text}");

    // The probe reference is a first-class resource.
    let resources = result_of(&mcp.request(6, "resources/list", json!({}))).clone();
    let uris: Vec<&str> = resources["resources"]
        .as_array()
        .expect("resources array")
        .iter()
        .filter_map(|resource| resource["uri"].as_str())
        .collect();
    assert!(uris.contains(&"impresario://docs/probes"), "uris: {uris:?}");
    let probes = result_of(&mcp.request(
        7,
        "resources/read",
        json!({ "uri": "impresario://docs/probes" }),
    ))
    .clone();
    let probes = probes["contents"][0]["text"]
        .as_str()
        .expect("probes doc text");
    assert!(probes.contains("unverifiable"));

    mcp.assert_clean();
}

#[test]
fn failed_run_returns_failure_screenshot_as_image() {
    const PLAY_FAILS: &str = "Play: Fails\n\nAct: Boom\n    Perform: Shot\n";
    let png = b"\x89PNG\r\n\x1a\nmock-failure".to_vec();
    let agent = TestAgent::start(
        MockAgentBuilder::new()
            .fail_command(1, WireErrorCode::CheckFailed, "scripted check failure")
            .screenshot(png.clone()),
    );
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(
        temp.path(),
        "",
        &[("d1".to_string(), agent.address.clone())],
        &[("fails.play", PLAY_FAILS)],
    );
    let mut mcp = Mcp::spawn(temp.path());

    let run = structured(&mcp.tools_call(1, "impresario_run", json!({ "devices": ["d1"] })));
    assert_eq!(run["exit_code"], json!(1));
    assert_eq!(run["status"], json!("failed"));
    assert_eq!(run["summary"]["acts_failed"], json!(1));
    let failure = &run["devices"][0]["plays"][0]["acts"][0]["failures"][0];
    assert_eq!(failure["message"], json!("scripted check failure"));
    let screenshot = failure["screenshot"]
        .as_str()
        .expect("failure screenshot path")
        .replace('\\', "/");
    assert!(screenshot.starts_with("screenshots/"));
    assert!(screenshot.ends_with(".png"));

    let listed = structured(&mcp.tools_call(2, "impresario_artifacts_list", json!({})));
    let images: Vec<&str> = listed["artifacts"]
        .as_array()
        .expect("artifacts array")
        .iter()
        .filter(|artifact| artifact["kind"] == json!("image"))
        .filter_map(|artifact| artifact["path"].as_str())
        .collect();
    assert!(
        images.contains(&screenshot.as_str()),
        "images: {images:?}, screenshot: {screenshot}"
    );

    // The screenshot comes back as MCP image content, byte for byte.
    let image = mcp.tools_call(3, "impresario_artifact_get", json!({ "path": screenshot }));
    let content = content_of(&image);
    assert_eq!(content[0]["type"], json!("image"));
    assert_eq!(content[0]["mimeType"], json!("image/png"));
    assert_eq!(
        content[0]["data"],
        json!(base64::engine::general_purpose::STANDARD.encode(&png))
    );

    mcp.assert_clean();
}

// ---------------------------------------------------------------------------
// INS-R5: the inspector view is an MCP resource with subscription support.
// The fake below serves only the loopback endpoints the bridge uses, so the
// test needs no device, connector or inspector process.
// ---------------------------------------------------------------------------

const VIEW_URI: &str = "impresario://inspector/phone/view";

/// A loopback stand-in for a running `impresario inspector`: `/api/status`,
/// `/api/view` and `/api/wait`, backed by a revision the test can advance.
struct FakeInspector {
    address: String,
    rev: Arc<(Mutex<u64>, Condvar)>,
    waiting: Arc<AtomicUsize>,
    stopping: Arc<AtomicBool>,
    input_bodies: Arc<Mutex<Vec<Value>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl FakeInspector {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake inspector");
        listener
            .set_nonblocking(true)
            .expect("nonblocking listener");
        let address = format!(
            "http://{}",
            listener.local_addr().expect("fake inspector address")
        );
        let rev = Arc::new((Mutex::new(7_u64), Condvar::new()));
        let waiting = Arc::new(AtomicUsize::new(0));
        let stopping = Arc::new(AtomicBool::new(false));
        let input_bodies = Arc::new(Mutex::new(Vec::new()));
        let thread = {
            let rev = Arc::clone(&rev);
            let waiting = Arc::clone(&waiting);
            let stopping = Arc::clone(&stopping);
            let input_bodies = Arc::clone(&input_bodies);
            std::thread::spawn(move || {
                while !stopping.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            // One thread per request: `/api/wait` blocks for
                            // seconds and must not stall a concurrent read.
                            let rev = Arc::clone(&rev);
                            let waiting = Arc::clone(&waiting);
                            let stopping = Arc::clone(&stopping);
                            let input_bodies = Arc::clone(&input_bodies);
                            std::thread::spawn(move || {
                                handle_fake_inspector(
                                    stream,
                                    &rev,
                                    &waiting,
                                    &stopping,
                                    &input_bodies,
                                );
                            });
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            })
        };
        Self {
            address,
            rev,
            waiting,
            stopping,
            input_bodies,
            thread: Some(thread),
        }
    }

    fn input_bodies(&self) -> Vec<Value> {
        self.input_bodies.lock().expect("input bodies lock").clone()
    }

    /// Write the discovery file the MCP bridge reads from `IMPRESARIO_HOME`.
    fn write_state(&self, home: &Path) {
        let state = json!({ "url": &self.address, "token": null, "device": "phone" });
        std::fs::write(home.join("inspector.json"), state.to_string())
            .expect("write inspector state");
    }

    /// Wait until the subscription watcher is blocked in `/api/wait`, so the
    /// next revision bump cannot slip between its status read and its poll.
    fn wait_until_polling(&self) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.waiting.load(Ordering::SeqCst) == 0 {
            assert!(Instant::now() < deadline, "the watcher never long-polled");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn bump(&self) {
        let (lock, changed) = &*self.rev;
        *lock.lock().expect("rev lock") += 1;
        changed.notify_all();
    }
}

impl Drop for FakeInspector {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        let (_, changed) = &*self.rev;
        changed.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn handle_fake_inspector(
    stream: TcpStream,
    rev: &Arc<(Mutex<u64>, Condvar)>,
    waiting: &AtomicUsize,
    stopping: &AtomicBool,
    input_bodies: &Arc<Mutex<Vec<Value>>>,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(stream.try_clone().expect("clone fake inspector stream"));
    let mut request = String::new();
    if reader.read_line(&mut request).is_err() {
        return;
    }
    let mut content_length = 0_usize;
    loop {
        let mut header = String::new();
        match reader.read_line(&mut header) {
            Ok(0) => break,
            Ok(_) if header == "\r\n" || header == "\n" => break,
            Ok(_) => {
                if let Some((name, value)) = header.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = value.trim().parse().unwrap_or(0);
                    }
                }
            }
            Err(_) => break,
        }
    }
    let mut raw_body = vec![0_u8; content_length];
    if content_length > 0 && reader.read_exact(&mut raw_body).is_err() {
        return;
    }
    let request_body = serde_json::from_slice::<Value>(&raw_body).ok();
    let method = request.split_whitespace().next().unwrap_or("");
    let target = request.split_whitespace().nth(1).unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let body = match (method, path) {
        ("POST", "/api/input") => {
            if let Some(value) = request_body {
                input_bodies.lock().expect("input bodies lock").push(value);
            }
            let rev = *rev.0.lock().expect("rev lock");
            json!({
                "ok": true,
                "data": {
                    "ok": true,
                    "rev": rev,
                    "status": fake_attachment(rev),
                },
            })
        }
        (_, "/api/status") => {
            let rev = *rev.0.lock().expect("rev lock");
            json!({
                "ok": true,
                "data": {
                    "url": "http://127.0.0.1",
                    "status": fake_attachment(rev),
                },
            })
        }
        (_, "/api/view") => {
            let rev = *rev.0.lock().expect("rev lock");
            json!({
                "ok": true,
                "data": {
                    "device": "phone",
                    "rev": rev,
                    "columns": ["Role", "Name"],
                    "rows": [["button", "Play"]],
                },
            })
        }
        (_, "/api/wait") => {
            waiting.fetch_add(1, Ordering::SeqCst);
            let since = query_value(query, "since").unwrap_or(0);
            let timeout = query_value(query, "timeout_ms")
                .unwrap_or(5_000)
                .min(10_000);
            let current = wait_for_rev(rev, stopping, since, Duration::from_millis(timeout));
            json!({
                "ok": true,
                "data": {
                    "changed": current > since,
                    "since": since,
                    "rev": current,
                    "status": fake_attachment(current),
                },
            })
        }
        _ => json!({
            "ok": false,
            "error": { "code": "NOT_FOUND", "message": format!("no fake route {path}") },
        }),
    };
    let body = body.to_string();
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let mut stream = stream;
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn fake_attachment(rev: u64) -> Value {
    json!({ "attached": true, "device": "phone", "platform": "web", "rev": rev })
}

fn query_value(query: &str, name: &str) -> Option<u64> {
    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            if key == name {
                return value.parse().ok();
            }
        }
    }
    None
}

fn wait_for_rev(
    rev: &Arc<(Mutex<u64>, Condvar)>,
    stopping: &AtomicBool,
    since: u64,
    timeout: Duration,
) -> u64 {
    let (lock, changed) = &**rev;
    let mut current = lock.lock().expect("rev lock");
    let deadline = Instant::now() + timeout;
    while *current <= since && !stopping.load(Ordering::SeqCst) {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let (guard, _) = changed
            .wait_timeout(current, deadline - now)
            .expect("rev wait");
        current = guard;
    }
    *current
}

#[test]
fn inspector_view_is_listed_read_and_subscribable() {
    let fake = FakeInspector::start();
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(temp.path(), "", &[], &[]);
    let home = temp.path().join("home");
    std::fs::create_dir_all(&home).expect("create home");
    fake.write_state(&home);

    let mut mcp = Mcp::spawn_with_home(temp.path(), Some(home.as_path()));
    let initialize = mcp.request(
        1,
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "impresario-tests", "version": "0" },
        }),
    );
    assert_eq!(
        result_of(&initialize)["capabilities"]["resources"]["subscribe"],
        json!(true)
    );
    mcp.notify("notifications/initialized");

    // The attached device's view appears beside the static docs.
    let resources = result_of(&mcp.request(2, "resources/list", json!({}))).clone();
    let entry = resources["resources"]
        .as_array()
        .expect("resources array")
        .iter()
        .find(|resource| resource["uri"] == json!(VIEW_URI))
        .expect("inspector view resource");
    assert_eq!(entry["mimeType"], json!("application/json"));
    assert_eq!(entry["_meta"]["impresario/device"], json!("phone"));
    assert_eq!(entry["_meta"]["impresario/rev"], json!(7));

    // Reading it returns the compact view as JSON text.
    let read = result_of(&mcp.request(3, "resources/read", json!({ "uri": VIEW_URI }))).clone();
    let text = read["contents"][0]["text"].as_str().expect("view text");
    let view: Value = serde_json::from_str(text).expect("view JSON");
    assert_eq!(view["device"], json!("phone"));
    assert_eq!(view["rows"][0][1], json!("Play"));

    // Another device's URI is not silently served.
    let wrong = mcp.request(
        4,
        "resources/read",
        json!({ "uri": "impresario://inspector/tablet/view" }),
    );
    assert_eq!(wrong["error"]["code"], json!(-32603));
    let message = wrong["error"]["message"].as_str().expect("error message");
    assert!(message.contains("phone"), "error message: {message}");

    // Static docs and other devices are not subscribable.
    let doc = mcp.request(
        5,
        "resources/subscribe",
        json!({ "uri": "impresario://docs/dsl" }),
    );
    assert_eq!(doc["error"]["code"], json!(-32602));
    let other = mcp.request(
        6,
        "resources/subscribe",
        json!({ "uri": "impresario://inspector/tablet/view" }),
    );
    assert_eq!(other["error"]["code"], json!(-32602));

    // Subscribing starts one watcher; a revision change becomes a
    // notifications/resources/updated message on the same stdout channel.
    let subscribed = mcp.request(7, "resources/subscribe", json!({ "uri": VIEW_URI }));
    assert_eq!(result_of(&subscribed), &json!({}));
    fake.wait_until_polling();
    fake.bump();
    let notification = mcp.recv_next();
    assert_eq!(
        notification["method"],
        json!("notifications/resources/updated")
    );
    assert_eq!(notification["params"]["uri"], json!(VIEW_URI));
    assert!(notification.get("id").is_none(), "{notification}");

    // A re-read reflects the bumped revision.
    let read = result_of(&mcp.request(8, "resources/read", json!({ "uri": VIEW_URI }))).clone();
    let text = read["contents"][0]["text"].as_str().expect("view text");
    assert!(text.contains("\"rev\": 8"), "view: {text}");

    // Unsubscribe is acknowledged and idempotent.
    let unsubscribed = mcp.request(9, "resources/unsubscribe", json!({ "uri": VIEW_URI }));
    assert_eq!(result_of(&unsubscribed), &json!({}));
    let again = mcp.request(10, "resources/unsubscribe", json!({ "uri": VIEW_URI }));
    assert_eq!(result_of(&again), &json!({}));

    mcp.assert_clean();
}

#[test]
fn inspector_hide_keyboard_posts_keyboard_input() {
    let fake = FakeInspector::start();
    let temp = tempfile::tempdir().expect("tempdir");
    write_workspace(temp.path(), "", &[], &[]);
    let home = temp.path().join("home");
    std::fs::create_dir_all(&home).expect("create home");
    fake.write_state(&home);

    let mut mcp = Mcp::spawn_with_home(temp.path(), Some(home.as_path()));
    let initialize = mcp.request(
        1,
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "impresario-tests", "version": "0" },
        }),
    );
    assert!(result_of(&initialize)["capabilities"]["tools"].is_object());
    mcp.notify("notifications/initialized");

    let tools = result_of(&mcp.request(2, "tools/list", json!({}))).clone();
    let names: Vec<&str> = tools["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .collect();
    assert!(
        names.contains(&"inspector_hide_keyboard"),
        "inspector_hide_keyboard missing from tools/list"
    );

    let hide = mcp.tools_call(3, "inspector_hide_keyboard", json!({}));
    let data = structured(&hide);
    assert_eq!(data["ok"], json!(true));
    assert_eq!(data["rev"], json!(7));
    assert_eq!(fake.input_bodies(), vec![json!({ "kind": "keyboard" })]);

    mcp.assert_clean();
}
