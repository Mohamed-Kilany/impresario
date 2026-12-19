//! INS-6.2: the host adapter for the opt-in `impresario_flutter` Layer B
//! bridge.
//!
//! The package's snapshot JSON intentionally mirrors
//! `InspectorSnapshotResponse`/`InspectorNode`, but it is still untrusted
//! input. This module parses one newline-delimited JSON request/response,
//! normalizes it into the wire message, and then reuses
//! [`crate::inspector::convert::snapshot_from_proto`] so node ids, parents,
//! budgets and degraded entries get exactly the same validation as Layer A.
//!
//! Failed probes back off for 1, 2, 5, 10, then 30 seconds. After a bridge
//! that produced at least one snapshot dies, Layer B is disabled for the rest
//! of the attachment so a missing bridge cannot slow Layer A polling.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use impresario_core::config::DeviceConfig;
use impresario_proto::v1 as pb;
use serde_json::{json, Map, Value};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::TcpStream;

/// The package caps incoming requests at 1 MiB; responses are bounded here
/// before they reach the normalizer.
const MAX_RESPONSE_BYTES: u64 = 32 * 1024 * 1024;
/// Ignore a bridge that only sends change events while we wait for a reply.
const MAX_EVENTS: usize = 64;
/// Keep the bridge attempt short enough that Layer A remains responsive.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// Match the inspector normalizer's budgets so the package prunes before the
/// host has to.
const BRIDGE_MAX_NODES: u32 = 5_000;
const BRIDGE_MAX_DEPTH: u32 = 80;

/// One acquisition attempt from the shared actor/watcher path.
#[derive(Debug)]
pub(crate) enum BridgeAttempt {
    /// The bridge is in a backoff window; go straight to Layer A.
    Skip,
    /// A validated Layer B snapshot.
    Snapshot(Box<pb::InspectorSnapshotResponse>),
    /// The bridge failed; Layer A is still used for this poll.
    Failed(String),
}

/// Shared Layer B client. Cheap to clone across the actor and push watcher.
#[derive(Clone)]
pub(crate) struct FlutterLayerB {
    bridge: BridgeClient,
    state: Arc<Mutex<LayerBState>>,
}

impl FlutterLayerB {
    pub(crate) fn new(endpoint: impl Into<String>, token: Option<String>) -> Self {
        Self {
            bridge: BridgeClient {
                endpoint: endpoint.into(),
                token,
            },
            state: Arc::new(Mutex::new(LayerBState {
                next_attempt: Instant::now(),
                failures: 0,
                proven: false,
                disabled: false,
            })),
        }
    }

    /// Endpoint (`host:port`) this attachment's bridge client talks to.
    pub(crate) fn endpoint(&self) -> &str {
        &self.bridge.endpoint
    }

    /// Try one snapshot. A failure never propagates: the caller falls back to
    /// the agent's Layer A acquisition.
    pub(crate) async fn snapshot(
        &self,
        request: &pb::InspectorSnapshotRequest,
        device: &DeviceConfig,
    ) -> BridgeAttempt {
        if !self.due() {
            return BridgeAttempt::Skip;
        }
        match self.bridge.snapshot(request, device).await {
            Ok(response) => {
                self.record_success();
                BridgeAttempt::Snapshot(Box::new(response))
            }
            Err(error) => {
                self.record_failure();
                BridgeAttempt::Failed(error)
            }
        }
    }

    fn due(&self) -> bool {
        let state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        !state.disabled && Instant::now() >= state.next_attempt
    }

    fn record_success(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        state.proven = true;
        state.failures = 0;
        state.next_attempt = Instant::now();
    }

    fn record_failure(&self) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        state.failures = state.failures.saturating_add(1);
        if state.proven {
            // The bridge worked once and then disappeared. Re-probing on
            // every Layer A tick would add latency to every snapshot.
            state.disabled = true;
        } else {
            state.next_attempt = Instant::now() + backoff(state.failures);
        }
    }
}

struct LayerBState {
    next_attempt: Instant,
    failures: u32,
    /// A snapshot has succeeded at least once for this attachment.
    proven: bool,
    /// A proven bridge failed; stop trying for this attachment.
    disabled: bool,
}

fn backoff(failures: u32) -> Duration {
    match failures {
        0 | 1 => Duration::from_secs(1),
        2 => Duration::from_secs(2),
        3 => Duration::from_secs(5),
        4 => Duration::from_secs(10),
        _ => Duration::from_secs(30),
    }
}

#[derive(Clone)]
struct BridgeClient {
    endpoint: String,
    token: Option<String>,
}

impl BridgeClient {
    async fn snapshot(
        &self,
        request: &pb::InspectorSnapshotRequest,
        device: &DeviceConfig,
    ) -> Result<pb::InspectorSnapshotResponse, String> {
        let stream =
            tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(self.endpoint.as_str()))
                .await
                .map_err(|_| {
                    format!(
                        "timed out connecting to the Flutter bridge at {}",
                        self.endpoint
                    )
                })?
                .map_err(|error| {
                    format!(
                        "cannot connect to the Flutter bridge at {}: {error}",
                        self.endpoint
                    )
                })?;
        tokio::time::timeout(REQUEST_TIMEOUT, self.exchange(stream, request, device))
            .await
            .map_err(|_| "the Flutter bridge request timed out".to_string())?
    }

    async fn exchange(
        &self,
        stream: TcpStream,
        request: &pb::InspectorSnapshotRequest,
        device: &DeviceConfig,
    ) -> Result<pb::InspectorSnapshotResponse, String> {
        let (read, mut write) = stream.into_split();
        let mut reader = BufReader::new(read.take(MAX_RESPONSE_BYTES));

        let hello = read_json_line(&mut reader).await?;
        if hello.get("event").and_then(Value::as_str) != Some("hello") {
            return Err("the endpoint did not send the Flutter bridge hello".to_string());
        }
        if let Some(framework) = hello.get("framework").and_then(Value::as_str) {
            if !framework.eq_ignore_ascii_case("flutter") {
                return Err(format!(
                    "the endpoint is not a Flutter bridge (framework={framework})"
                ));
            }
        }
        if let Some(methods) = hello.get("methods").and_then(Value::as_array) {
            if !methods
                .iter()
                .any(|method| method.as_str() == Some("snapshot"))
            {
                return Err("the Flutter bridge does not expose snapshot".to_string());
            }
        }

        let id = 1_u64;
        let (max_nodes, max_depth) = bridge_budgets(request);
        let mut message = json!({
            "id": id,
            "method": "snapshot",
            "params": {
                "min_visible_fraction": request.min_visible_fraction,
                "max_nodes": max_nodes,
                "max_depth": max_depth,
                "include_raw": request.include_raw,
                "include_secure_values": false,
                "include_system_ui": request.include_system_ui,
                "include_widgets": request.include_widgets,
            }
        });
        if let (Some(token), Some(object)) = (&self.token, message.as_object_mut()) {
            object.insert("token".to_string(), Value::String(token.clone()));
        }
        let mut line = serde_json::to_vec(&message)
            .map_err(|error| format!("cannot encode the Flutter bridge request: {error}"))?;
        line.push(b'\n');
        write
            .write_all(&line)
            .await
            .map_err(|error| format!("cannot write to the Flutter bridge: {error}"))?;
        write
            .flush()
            .await
            .map_err(|error| format!("cannot flush the Flutter bridge request: {error}"))?;

        for _ in 0..MAX_EVENTS {
            let reply = read_json_line(&mut reader).await?;
            if reply.get("event").is_some() {
                continue;
            }
            if reply.get("id").and_then(Value::as_u64) != Some(id) {
                return Err("the Flutter bridge replied with an unexpected id".to_string());
            }
            if reply.get("ok").and_then(Value::as_bool) != Some(true) {
                let code = reply
                    .pointer("/error/code")
                    .and_then(Value::as_str)
                    .unwrap_or("ERROR");
                let message = reply
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .unwrap_or("the bridge rejected the request");
                return Err(format!("{code}: {message}"));
            }
            let result = reply
                .get("result")
                .ok_or_else(|| "the Flutter bridge reply has no result".to_string())?;
            return response_from_json(result, device);
        }
        Err("the Flutter bridge sent too many events".to_string())
    }
}

/// The bridge is tree-only, so it honours the request budget but never lets a
/// caller ask for more than the protocol caps. Zero means "use the cap".
fn bridge_budgets(request: &pb::InspectorSnapshotRequest) -> (u32, u32) {
    let max_nodes = if request.max_nodes == 0 {
        BRIDGE_MAX_NODES
    } else {
        request.max_nodes.min(BRIDGE_MAX_NODES)
    };
    let max_depth = if request.max_depth == 0 {
        BRIDGE_MAX_DEPTH
    } else {
        request.max_depth.min(BRIDGE_MAX_DEPTH)
    };
    (max_nodes, max_depth)
}

async fn read_json_line<R>(reader: &mut R) -> Result<Value, String>
where
    R: tokio::io::AsyncBufRead + Unpin,
{
    let mut line = String::new();
    let read = reader
        .read_line(&mut line)
        .await
        .map_err(|error| format!("cannot read from the Flutter bridge: {error}"))?;
    if read == 0 {
        return Err("the Flutter bridge closed the connection".to_string());
    }
    if !line.ends_with('\n') {
        return Err(format!(
            "the Flutter bridge response exceeded {MAX_RESPONSE_BYTES} bytes"
        ));
    }
    let line = line.trim();
    if line.is_empty() {
        return Err("the Flutter bridge sent an empty line".to_string());
    }
    serde_json::from_str(line).map_err(|error| format!("invalid Flutter bridge JSON: {error}"))
}

/// Convert one package snapshot object into the wire message. The caller then
/// normalizes it with the same function as Layer A.
fn response_from_json(
    value: &Value,
    device: &DeviceConfig,
) -> Result<pb::InspectorSnapshotResponse, String> {
    let Some(object) = value.as_object() else {
        return Err("the Flutter bridge snapshot is not a JSON object".to_string());
    };
    let framework = object
        .get("framework")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !framework.eq_ignore_ascii_case("flutter") {
        return Err(format!(
            "the endpoint returned a non-Flutter snapshot (framework={framework:?})"
        ));
    }

    let screen = object.get("screen").and_then(Value::as_object);
    let logical_w = screen
        .and_then(|screen| screen.get("logical_w"))
        .and_then(Value::as_f64)
        .or_else(|| object.get("logical_w").and_then(Value::as_f64))
        .unwrap_or(0.0);
    let logical_h = screen
        .and_then(|screen| screen.get("logical_h"))
        .and_then(Value::as_f64)
        .or_else(|| object.get("logical_h").and_then(Value::as_f64))
        .unwrap_or(0.0);
    let scale = screen
        .and_then(|screen| screen.get("scale"))
        .and_then(Value::as_f64)
        .or_else(|| object.get("pixel_ratio").and_then(Value::as_f64))
        .unwrap_or(1.0);
    let nodes: Vec<pb::InspectorNode> = object
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| "the Flutter bridge snapshot has no nodes array".to_string())?
        .iter()
        .map(node_from_json)
        .collect();
    let degraded: Vec<String> = object
        .get("degraded")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    Ok(pb::InspectorSnapshotResponse {
        rev: u64_of(object, "rev"),
        device_name: device.name.clone(),
        platform: platform_from_name(object.get("platform").and_then(Value::as_str)),
        logical_width: logical_w as f32,
        logical_height: logical_h as f32,
        viewport_x: 0.0,
        viewport_y: 0.0,
        viewport_width: logical_w as f32,
        viewport_height: logical_h as f32,
        pixel_ratio: scale as f32,
        settled: bool_or(object, "settled", true),
        acquisition_ms: u32_of(object, "acquisition_ms"),
        nodes,
        degraded,
        focused_id: u64_of(object, "focused_id"),
        timestamp_unix_ms: u64_of(object, "timestamp_unix_ms"),
        error: None,
        screenshot_png: Vec::new(),
        screenshot_width: 0,
        screenshot_height: 0,
        truncated: bool_of(object, "truncated"),
    })
}

fn node_from_json(value: &Value) -> pb::InspectorNode {
    let Some(object) = value.as_object() else {
        return pb::InspectorNode::default();
    };
    pb::InspectorNode {
        id: u64_of(object, "id"),
        parent_id: u64_of(object, "parent_id"),
        role: string_of(object, "role"),
        name: string_of(object, "name"),
        text: string_of(object, "text"),
        test_id: string_of(object, "test_id"),
        raw_id: string_of(object, "raw_id"),
        bounds: rect_from_json(object.get("bounds")),
        viewport_bounds: rect_from_json(object.get("viewport_bounds")),
        focused: bool_of(object, "focused"),
        enabled: bool_or(object, "enabled", true),
        selected: bool_of(object, "selected"),
        checked: object.get("checked").and_then(Value::as_bool),
        expanded: object.get("expanded").and_then(Value::as_bool),
        pressed: object.get("pressed").and_then(Value::as_bool),
        readonly: bool_of(object, "readonly"),
        required: bool_of(object, "required"),
        hidden: bool_of(object, "hidden"),
        secure: bool_of(object, "secure"),
        system_ui: bool_of(object, "system_ui"),
        scrollable: bool_of(object, "scrollable"),
        can_scroll_backward: bool_of(object, "can_scroll_backward"),
        can_scroll_forward: bool_of(object, "can_scroll_forward"),
        scroll_axis: string_of(object, "scroll_axis"),
        children_hidden_count: u32_of(object, "children_hidden_count"),
        raw: raw_of(object),
        value: string_of(object, "value"),
        label: string_of(object, "label"),
        description: string_of(object, "description"),
        placeholder: string_of(object, "placeholder"),
        alt: string_of(object, "alt"),
        title: string_of(object, "title"),
        css_selector: string_of(object, "css_selector"),
        xpath: string_of(object, "xpath"),
        visible_fraction: f32_of(object, "visible_fraction"),
        escapes_clip: bool_of(object, "escapes_clip"),
        depth: u32_of(object, "depth"),
        text_truncated: bool_of(object, "text_truncated"),
        widget_type: string_of(object, "widget_type"),
        widget_key: string_of(object, "widget_key"),
        source_location: string_of(object, "source_location"),
    }
}

fn platform_from_name(name: Option<&str>) -> i32 {
    let name = name.unwrap_or_default().to_ascii_lowercase();
    match name.as_str() {
        "web" => pb::Platform::Web as i32,
        "webos" => pb::Platform::Webos as i32,
        "tizen" => pb::Platform::Tizen as i32,
        "android" => pb::Platform::Android as i32,
        "androidtv" | "android_tv" | "android-tv" => pb::Platform::AndroidTv as i32,
        "ios" => pb::Platform::Ios as i32,
        "tvos" => pb::Platform::Tvos as i32,
        // Desktop Flutter targets have no wire enum; the normalizer falls
        // back to the configured device platform.
        _ => pb::Platform::Unspecified as i32,
    }
}

fn rect_from_json(value: Option<&Value>) -> Option<pb::InspectorRect> {
    let object = value?.as_object()?;
    Some(pb::InspectorRect {
        x: f32_of(object, "x"),
        y: f32_of(object, "y"),
        w: f32_of(object, "w"),
        h: f32_of(object, "h"),
    })
}

fn raw_of(object: &Map<String, Value>) -> String {
    match object.get("raw") {
        Some(Value::String(value)) => value.clone(),
        Some(value @ (Value::Object(_) | Value::Array(_))) => {
            serde_json::to_string(value).unwrap_or_default()
        }
        _ => String::new(),
    }
}

fn u64_of(object: &Map<String, Value>, key: &str) -> u64 {
    object.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn u32_of(object: &Map<String, Value>, key: &str) -> u32 {
    u32::try_from(u64_of(object, key)).unwrap_or(u32::MAX)
}

fn f32_of(object: &Map<String, Value>, key: &str) -> f32 {
    object.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32
}

fn bool_of(object: &Map<String, Value>, key: &str) -> bool {
    object.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn bool_or(object: &Map<String, Value>, key: &str, default: bool) -> bool {
    object.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn string_of(object: &Map<String, Value>, key: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use impresario_core::platforms::Platform;
    use impresario_locator::{Rect, Role};

    fn device() -> DeviceConfig {
        DeviceConfig::new("phone", Platform::Android, "127.0.0.1")
    }

    fn fixture() -> Value {
        json!({
            "rev": 12,
            "framework": "flutter",
            "platform": "android",
            "screen": {
                "logical_w": 393.0,
                "logical_h": 852.0,
                "pixel_w": 1080,
                "pixel_h": 2340,
                "scale": 2.75,
                "rotation": 0,
                "safe_insets": {"top": 24.0, "right": 0.0, "bottom": 0.0, "left": 0.0},
                "focus_model": "POINTER"
            },
            "nodes": [
                {
                    "id": 1,
                    "parent_id": 0,
                    "role": "generic",
                    "bounds": {"x": 0.0, "y": 0.0, "w": 393.0, "h": 852.0},
                    "viewport_bounds": {"x": 0.0, "y": 0.0, "w": 393.0, "h": 852.0},
                    "visible_fraction": 1.0
                },
                {
                    "id": 2,
                    "parent_id": 1,
                    "role": "button",
                    "name": "Sign in",
                    "text": "Sign in",
                    "test_id": "login.submit",
                    "bounds": {"x": 16.0, "y": 100.0, "w": 120.0, "h": 48.0},
                    "viewport_bounds": {"x": 16.0, "y": 100.0, "w": 120.0, "h": 48.0},
                    "focused": true,
                    "enabled": true,
                    "visible_fraction": 1.0,
                    "raw": "{\"semantics_id\":2,\"flags\":[\"isButton\"],\"actions\":[\"tap\"]}",
                    "widget_type": "TextButton",
                    "widget_key": "['login.submit']",
                    "source_location": "lib/login.dart:42:9"
                },
                {
                    "id": 3,
                    "parent_id": 1,
                    "role": "textbox",
                    "name": "Email",
                    "label": "Email",
                    "value": "qa@example.test",
                    "test_id": "login.email",
                    "bounds": {"x": 16.0, "y": 160.0, "w": 360.0, "h": 48.0},
                    "viewport_bounds": {"x": 16.0, "y": 160.0, "w": 360.0, "h": 48.0},
                    "visible_fraction": 1.0
                }
            ],
            "degraded": [],
            "truncated": false,
            "focused_id": 2,
            "timestamp_unix_ms": 1_700_000_000_000_u64,
            "acquisition_ms": 4
        })
    }

    #[test]
    fn parses_tagged_snapshot_through_the_shared_normalizer() {
        let response = response_from_json(&fixture(), &device()).expect("snapshot");
        assert_eq!(response.platform, pb::Platform::Android as i32);
        assert_eq!(response.logical_width, 393.0);
        assert_eq!(response.pixel_ratio, 2.75);
        assert_eq!(response.focused_id, 2);
        assert_eq!(response.acquisition_ms, 4);

        let snapshot = crate::inspector::convert::snapshot_from_proto(&response, &device());
        assert_eq!(snapshot.nodes.len(), 3);
        let button = snapshot.find(2).expect("button");
        assert_eq!(button.role, Role::Button);
        assert_eq!(button.test_id.as_deref(), Some("login.submit"));
        assert_eq!(button.bounds, Rect::new(16.0, 100.0, 120.0, 48.0));
        assert!(button.state.focused);
        assert_eq!(
            button.raw.get("raw").map(String::as_str),
            Some("{\"semantics_id\":2,\"flags\":[\"isButton\"],\"actions\":[\"tap\"]}")
        );
        assert_eq!(button.widget_type.as_deref(), Some("TextButton"));
        assert_eq!(button.widget_key.as_deref(), Some("['login.submit']"));
        assert_eq!(
            button.source_location.as_deref(),
            Some("lib/login.dart:42:9")
        );
        let email = snapshot.find(3).expect("email");
        assert_eq!(email.test_id.as_deref(), Some("login.email"));
        assert_eq!(email.value, "qa@example.test");
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn preserves_label_fallback_and_offscreen_fraction() {
        let mut value = fixture();
        value["nodes"] = json!([
            {
                "id": 1,
                "parent_id": 0,
                "role": "generic",
                "label": "login.submit",
                "bounds": {"x": 0.0, "y": 900.0, "w": 100.0, "h": 40.0},
                "visible_fraction": 0.0
            }
        ]);
        let response = response_from_json(&value, &device()).expect("snapshot");
        let snapshot = crate::inspector::convert::snapshot_from_proto(&response, &device());
        let node = snapshot.find(1).expect("node");
        assert_eq!(node.label, "login.submit");
        assert_eq!(node.visible_fraction, 0.0);
    }

    #[test]
    fn rejects_non_flutter_and_malformed_payloads() {
        let mut value = fixture();
        value["framework"] = json!("native");
        assert!(response_from_json(&value, &device()).is_err());

        let mut value = fixture();
        value["nodes"] = json!("not an array");
        assert!(response_from_json(&value, &device()).is_err());

        let mut value = fixture();
        value["nodes"] = json!([42, {"id": 0}, {"id": 1, "parent_id": 0}]);
        let response = response_from_json(&value, &device()).expect("snapshot");
        let snapshot = crate::inspector::convert::snapshot_from_proto(&response, &device());
        assert_eq!(snapshot.nodes.len(), 1);
        assert!(snapshot.degraded.iter().any(|entry| {
            entry.reason == impresario_inspector_core::snapshot::DegradedReason::Error
        }));
    }

    #[test]
    fn unknown_platform_falls_back_to_the_device() {
        let mut value = fixture();
        value["platform"] = json!("macos");
        let response = response_from_json(&value, &device()).expect("snapshot");
        assert_eq!(response.platform, pb::Platform::Unspecified as i32);
        let snapshot = crate::inspector::convert::snapshot_from_proto(&response, &device());
        assert_eq!(snapshot.platform, Platform::Android);
    }

    #[test]
    fn bridge_exposes_its_configured_endpoint() {
        let bridge = FlutterLayerB::new("127.0.0.1:7312", None);
        assert_eq!(bridge.endpoint(), "127.0.0.1:7312");
    }

    #[test]
    fn bridge_backoff_is_bounded_and_a_proven_bridge_is_disabled() {
        assert_eq!(backoff(1), Duration::from_secs(1));
        assert_eq!(backoff(2), Duration::from_secs(2));
        assert_eq!(backoff(3), Duration::from_secs(5));
        assert_eq!(backoff(4), Duration::from_secs(10));
        assert_eq!(backoff(9), Duration::from_secs(30));

        let bridge = FlutterLayerB::new("127.0.0.1:1", None);
        bridge.record_failure();
        assert!(!bridge.due(), "a first failure backs off before Layer A");

        let bridge = FlutterLayerB::new("127.0.0.1:1", None);
        bridge.record_success();
        bridge.record_failure();
        assert!(!bridge.due(), "a proven bridge is disabled after a failure");
    }

    #[test]
    fn bridge_budgets_default_and_cap() {
        let mut request = pb::InspectorSnapshotRequest::default();
        assert_eq!(
            bridge_budgets(&request),
            (BRIDGE_MAX_NODES, BRIDGE_MAX_DEPTH)
        );

        request.max_nodes = 250;
        request.max_depth = 12;
        assert_eq!(bridge_budgets(&request), (250, 12));

        request.max_nodes = u32::MAX;
        request.max_depth = u32::MAX;
        assert_eq!(
            bridge_budgets(&request),
            (BRIDGE_MAX_NODES, BRIDGE_MAX_DEPTH)
        );
    }

    #[tokio::test]
    async fn bridge_round_trip_sends_params_and_token() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.expect("accept");
            let (read, mut write) = socket.into_split();
            let mut reader = BufReader::new(read);
            write
                .write_all(
                    b"{\"event\":\"hello\",\"protocol\":1,\"framework\":\"flutter\",\
                      \"methods\":[\"snapshot\"]}\n",
                )
                .await
                .expect("hello");
            let mut line = String::new();
            reader.read_line(&mut line).await.expect("request");
            let request: Value = serde_json::from_str(line.trim()).expect("json");
            assert_eq!(request["method"], "snapshot");
            assert_eq!(request["token"], "secret");
            assert_eq!(request["params"]["max_nodes"], json!(5000));
            assert_eq!(request["params"]["include_raw"], json!(true));
            assert_eq!(request["params"]["include_widgets"], json!(true));
            assert_eq!(request["params"]["min_visible_fraction"], json!(0.25));
            let reply = json!({"id": request["id"], "ok": true, "result": fixture()});
            let mut bytes = serde_json::to_vec(&reply).expect("reply");
            bytes.push(b'\n');
            write.write_all(&bytes).await.expect("reply write");
        });
        let bridge = FlutterLayerB::new(
            format!("127.0.0.1:{}", address.port()),
            Some("secret".to_string()),
        );
        let request = pb::InspectorSnapshotRequest {
            include_raw: true,
            include_widgets: true,
            min_visible_fraction: 0.25,
            ..Default::default()
        };
        match bridge.snapshot(&request, &device()).await {
            BridgeAttempt::Snapshot(response) => assert_eq!(response.rev, 12),
            other => panic!("unexpected attempt: {other:?}"),
        }
        server.await.expect("server");
    }

    #[tokio::test]
    async fn bridge_reports_unauthorized() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.expect("accept");
            let (read, mut write) = socket.into_split();
            let mut reader = BufReader::new(read);
            write
                .write_all(b"{\"event\":\"hello\",\"protocol\":1,\"framework\":\"flutter\"}\n")
                .await
                .expect("hello");
            let mut line = String::new();
            reader.read_line(&mut line).await.expect("request");
            write
                .write_all(
                    b"{\"id\":1,\"ok\":false,\"error\":{\"code\":\"UNAUTHORIZED\",\
                      \"message\":\"A valid bridge token is required.\"}}\n",
                )
                .await
                .expect("error reply");
        });
        let bridge = FlutterLayerB::new(format!("127.0.0.1:{}", address.port()), None);
        let request = pb::InspectorSnapshotRequest::default();
        match bridge.snapshot(&request, &device()).await {
            BridgeAttempt::Failed(error) => assert!(error.contains("UNAUTHORIZED")),
            other => panic!("unexpected attempt: {other:?}"),
        }
        server.await.expect("server");
    }
}
