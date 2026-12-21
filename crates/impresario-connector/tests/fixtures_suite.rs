//! Connector integration suite (TASK.md phase 4 accept): the same fixture
//! scenarios against headless Chromium for the `raw` backend (always) and the
//! `chromiumoxide` backend (feature `chromiumoxide-backend`).
//!
//! The suite drives `impresario-proto`'s generated client directly (the
//! connector keeps "no other edges"): an in-process tonic server hosts
//! [`ConnectorService`], the fixtures live in `fixtures/web/*.html`, and the
//! tests skip cleanly when no Chromium is installed (set `CHROME_BIN`).
//!
//! `cargo test -p impresario-connector --features chromiumoxide-backend`

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use impresario_connector::launch::{find_chromium, launch_chromium_at, LaunchedBrowser};
use impresario_connector::png::png_dimensions;
use impresario_connector::server::{ConnectorService, SessionManager};
use impresario_proto::v1 as pb;
use impresario_proto::v1::agent_client::AgentClient;
use impresario_proto::v1::agent_server::AgentServer;
use impresario_proto::v1::inspector_client::InspectorClient;
use impresario_proto::v1::inspector_server::InspectorServer;
use tokio::sync::mpsc;
use tokio_stream::wrappers::{ReceiverStream, TcpListenerStream};
use tonic::transport::Channel;
use tonic::{Request, Status};

// ---------------------------------------------------------------------------
// small assertion helpers
// ---------------------------------------------------------------------------

fn expect_ok(result: &pb::CommandResult) {
    assert!(
        result.ok,
        "expected ok for '{}', got {:?}",
        result.command_id, result.error
    );
}

fn expect_code(result: &pb::CommandResult, code: pb::ErrorCode) {
    assert!(
        !result.ok,
        "expected failure ({code:?}) for '{}'",
        result.command_id
    );
    let error = result.error.as_ref().expect("error payload");
    assert_eq!(
        error.code, code as i32,
        "unexpected error for '{}': {error:?}",
        result.command_id
    );
}

fn error_of(result: &pb::CommandResult) -> &pb::ErrorInfo {
    result.error.as_ref().expect("error payload")
}

// ---------------------------------------------------------------------------
// proto builders
// ---------------------------------------------------------------------------

fn selector(strategy: pb::SelectorStrategy, value: &str) -> pb::Selector {
    pb::Selector {
        strategy: strategy as i32,
        value: value.to_string(),
        index: 0,
        snapshot_rev: 0,
        node_id: 0,
    }
}

fn css(value: &str) -> pb::Selector {
    selector(pb::SelectorStrategy::Css, value)
}

fn xpath(value: &str) -> pb::Selector {
    selector(pb::SelectorStrategy::Xpath, value)
}

fn text(value: &str) -> pb::Selector {
    selector(pb::SelectorStrategy::Text, value)
}

fn locator(value: &str) -> pb::Selector {
    selector(pb::SelectorStrategy::Locator, value)
}

fn locator_index(value: &str, index: u32) -> pb::Selector {
    pb::Selector {
        strategy: pb::SelectorStrategy::Locator as i32,
        value: value.to_string(),
        index,
        snapshot_rev: 0,
        node_id: 0,
    }
}

fn action(kind: pb::ActionType, selector: Option<pb::Selector>) -> pb::RunAction {
    pb::RunAction {
        r#type: kind as i32,
        selector,
        text: String::new(),
        direction: 0,
        count: 0,
        duration_ms: 0,
    }
}

fn body(action: pb::RunAction) -> pb::command::Body {
    pb::command::Body::RunAction(action)
}

fn check_body(
    kind: pb::CheckKind,
    selector: pb::Selector,
    expected_text: &str,
    expected_count: u32,
) -> pb::command::Body {
    pb::command::Body::ValidateCheck(pb::ValidateCheck {
        selector: Some(selector),
        kind: kind as i32,
        expected_text: expected_text.to_string(),
        expected_count,
    })
}

fn probe_body(kind: pb::ProbeKind, selector: pb::Selector) -> pb::command::Body {
    pb::command::Body::Probe(pb::ProbeCommand {
        kind: kind as i32,
        selector: Some(selector),
        claims: Vec::new(),
        assertions: Vec::new(),
        min_confidence: pb::ProbeConfidence::Corroborated as i32,
        window_ms: 3_000,
        require_decoded: false,
        require_source: false,
        min_coverage: 0.0,
    })
}

fn claim(id: &str) -> pb::ProbeClaim {
    pb::ProbeClaim {
        claim: id.to_string(),
        negated: false,
    }
}

fn assertion(property: &str, operator: &str, value: &str) -> pb::ProbeAssertion {
    pb::ProbeAssertion {
        property: property.to_string(),
        operator: operator.to_string(),
        value: value.to_string(),
        negated: false,
    }
}

fn command(id: &str, body: pb::command::Body, timeout_ms: u32) -> pb::Command {
    pb::Command {
        command_id: id.to_string(),
        timeout_ms,
        body: Some(body),
    }
}

// ---------------------------------------------------------------------------
// harness
// ---------------------------------------------------------------------------

struct Handshake {
    platform: i32,
    endpoint: String,
    app_url: String,
    options: Vec<(String, String)>,
    token: Option<String>,
    protocol: String,
}

fn suite_options(backend: &str, page_match: &str) -> Vec<(String, String)> {
    vec![
        ("cdp_backend".to_string(), backend.to_string()),
        ("page_match".to_string(), page_match.to_string()),
        ("poll_interval_ms".to_string(), "50".to_string()),
    ]
}

struct Harness {
    client: AgentClient<Channel>,
    inspector: InspectorClient<Channel>,
    manager: Arc<SessionManager>,
    token: Option<String>,
}

impl Harness {
    async fn start(token: Option<&str>) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test server");
        let addr = listener.local_addr().expect("test server address");
        let service = ConnectorService::new(token.map(str::to_string));
        let manager = service.manager().clone();
        let inspector_service = impresario_connector::inspector::InspectorService::new(
            manager.clone(),
            token.map(str::to_string),
        );
        tokio::spawn(async move {
            tonic::transport::Server::builder()
                .add_service(AgentServer::new(service))
                .add_service(InspectorServer::new(inspector_service))
                .serve_with_incoming(TcpListenerStream::new(listener))
                .await
                .expect("test server");
        });
        let client = AgentClient::connect(format!("http://{addr}"))
            .await
            .expect("connect test client");
        let inspector = InspectorClient::connect(format!("http://{addr}"))
            .await
            .expect("connect inspector client");
        Self {
            client,
            inspector,
            manager,
            token: token.map(str::to_string),
        }
    }

    async fn handshake(&mut self, spec: Handshake) -> Result<pb::HandshakeResponse, Status> {
        let mut request = Request::new(pb::HandshakeRequest {
            protocol_version: spec.protocol,
            master_version: "test".to_string(),
            device_name: "fixture".to_string(),
            platform: spec.platform,
            target_endpoint: spec.endpoint,
            app_id: String::new(),
            app_url: spec.app_url,
            options: spec.options.into_iter().collect(),
            auth_token: spec.token.clone().unwrap_or_default(),
        });
        if let Some(token) = spec.token.as_deref() {
            if let Ok(value) = token.parse() {
                request.metadata_mut().insert("x-impresario-token", value);
            }
        }
        self.client
            .handshake(request)
            .await
            .map(|response| response.into_inner())
    }

    fn request_with_session<T>(&self, session_id: &str, message: T) -> Request<T> {
        let mut request = Request::new(message);
        request.metadata_mut().insert(
            "x-impresario-session-id",
            session_id.parse().expect("session id"),
        );
        if let Some(token) = self.token.as_deref() {
            if let Ok(value) = token.parse() {
                request.metadata_mut().insert("x-impresario-token", value);
            }
        }
        request
    }

    async fn shutdown(&mut self, session_id: &str) {
        let request = self.request_with_session(
            session_id,
            pb::ShutdownRequest {
                terminate_app: false,
            },
        );
        self.client.shutdown(request).await.expect("shutdown rpc");
    }

    async fn capture_screenshot(&mut self, session_id: &str) -> pb::ScreenshotResponse {
        let request = self.request_with_session(session_id, pb::ScreenshotRequest {});
        self.client
            .capture_screenshot(request)
            .await
            .expect("capture rpc")
            .into_inner()
    }
}

/// One open `Session` stream plus its command channel.
struct Driver {
    session_id: String,
    events: tonic::Streaming<pb::Event>,
    commands: mpsc::Sender<pb::Command>,
    next: u32,
    /// Results read while waiting for another command (a cancel's own result
    /// can arrive after the cancelled command's result).
    seen: std::collections::HashMap<String, pb::CommandResult>,
}

impl Driver {
    async fn open(client: &mut AgentClient<Channel>, session_id: &str) -> Self {
        let (commands, receiver) = mpsc::channel::<pb::Command>(64);
        let mut request = Request::new(ReceiverStream::new(receiver));
        request.metadata_mut().insert(
            "x-impresario-session-id",
            session_id.parse().expect("session id"),
        );
        let events = client
            .session(request)
            .await
            .expect("session rpc")
            .into_inner();
        Self {
            session_id: session_id.to_string(),
            events,
            commands,
            next: 0,
            seen: std::collections::HashMap::new(),
        }
    }

    /// Send one command, return its id.
    async fn send(&mut self, body: pb::command::Body, timeout_ms: u32) -> String {
        self.next += 1;
        let id = format!("cmd-{}", self.next);
        let command = command(&id, body, timeout_ms);
        self.commands.send(command).await.expect("send command");
        id
    }

    /// Send one command and wait for its result.
    async fn run(&mut self, body: pb::command::Body, timeout_ms: u32) -> pb::CommandResult {
        let id = self.send(body, timeout_ms).await;
        self.await_result(&id).await
    }

    /// Send one command, expect `ok`.
    async fn run_ok(&mut self, body: pb::command::Body, timeout_ms: u32) -> pb::CommandResult {
        let result = self.run(body, timeout_ms).await;
        expect_ok(&result);
        result
    }

    /// Send one command, expect a specific error code.
    async fn run_expect(
        &mut self,
        body: pb::command::Body,
        timeout_ms: u32,
        code: pb::ErrorCode,
    ) -> pb::CommandResult {
        let result = self.run(body, timeout_ms).await;
        expect_code(&result, code);
        result
    }

    async fn await_result(&mut self, id: &str) -> pb::CommandResult {
        if let Some(result) = self.seen.remove(id) {
            return result;
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let message = tokio::time::timeout(remaining, self.events.message())
                .await
                .unwrap_or_else(|_| panic!("timed out waiting for the result of '{id}'"))
                .expect("session stream");
            let Some(event) = message else {
                panic!("session stream ended while waiting for '{id}'");
            };
            match event.body {
                Some(pb::event::Body::Result(result)) => {
                    if result.command_id == id {
                        return result;
                    }
                    self.seen.insert(result.command_id.clone(), result);
                }
                Some(pb::event::Body::Heartbeat(_)) | None => {}
                Some(pb::event::Body::Closed(closed)) => {
                    panic!("session closed while waiting for '{id}': {closed:?}");
                }
            }
        }
    }

    /// Read events until `SessionClosed`; panics on timeout.
    async fn await_closed(&mut self) -> pb::SessionClosed {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let message = tokio::time::timeout(remaining, self.events.message())
                .await
                .expect("timed out waiting for SessionClosed")
                .expect("session stream");
            match message {
                Some(event) => match event.body {
                    Some(pb::event::Body::Closed(closed)) => return closed,
                    Some(pb::event::Body::Heartbeat(_))
                    | Some(pb::event::Body::Result(_))
                    | None => {}
                },
                None => panic!("session stream ended without SessionClosed"),
            }
        }
    }

    async fn text_is(&mut self, selector: pb::Selector, expected: &str) {
        let result = self
            .run_ok(
                check_body(pb::CheckKind::TextEquals, selector, expected, 0),
                2_000,
            )
            .await;
        assert_eq!(result.observed_text, expected, "observed text");
    }

    async fn text_contains(&mut self, selector: pb::Selector, needle: &str) {
        self.run_ok(
            check_body(pb::CheckKind::TextContainsCheck, selector, needle, 0),
            2_000,
        )
        .await;
    }

    async fn check_visible(&mut self, selector: pb::Selector, timeout_ms: u32) {
        self.run_ok(
            check_body(pb::CheckKind::Visible, selector, "", 0),
            timeout_ms,
        )
        .await;
    }

    async fn check_fails(
        &mut self,
        kind: pb::CheckKind,
        selector: pb::Selector,
        expected_text: &str,
        timeout_ms: u32,
    ) -> pb::CommandResult {
        self.run_expect(
            check_body(kind, selector, expected_text, 0),
            timeout_ms,
            pb::ErrorCode::CheckFailed,
        )
        .await
    }
}

// ---------------------------------------------------------------------------
// Chromium fixtures
// ---------------------------------------------------------------------------

fn fixture_url(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("web")
        .join(name);
    let resolved = path.canonicalize().expect("fixture file exists");
    let text = resolved.to_string_lossy().replace('\\', "/");
    // `canonicalize` yields Windows verbatim paths (`\\?\D:\...`); Chromium's
    // file-URL parser rejects them and silently opens `chrome://newtab`.
    let text = text.strip_prefix("//?/").unwrap_or(&text);
    if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
}

/// Launch a test-managed headless Chromium with one fixture page open
/// (headless Chromium rejects several startup URLs).
async fn start_chrome(page: &str) -> Option<LaunchedBrowser> {
    find_chromium()?;
    let args = vec![
        "--disable-gpu".to_string(),
        "--mute-audio".to_string(),
        "--window-size=1100,800".to_string(),
        // I-37: the renderer must keep producing frames (scroll events).
        "--disable-background-timer-throttling".to_string(),
        "--disable-backgrounding-occluded-windows".to_string(),
        "--disable-renderer-backgrounding".to_string(),
        // INS-R7: file:// fixtures nest same-origin iframes.
        "--allow-file-access-from-files".to_string(),
    ];
    Some(
        launch_chromium_at(true, &fixture_url(page), &args)
            .await
            .expect("launch chromium"),
    )
}

// ---------------------------------------------------------------------------
// the fixture suite (both backends)
// ---------------------------------------------------------------------------

async fn run_fixture_suite(backend: &str) {
    let Some(mut chrome) = start_chrome("index.html").await else {
        eprintln!("skipping fixture suite ({backend}): no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;

    // --- handshake, capabilities, device info ------------------------------
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint: endpoint.clone(),
            app_url: String::new(),
            options: suite_options(backend, "index.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("handshake rpc");
    assert!(
        response.accepted,
        "[{backend}] handshake rejected: {:?}",
        response.error
    );
    let capabilities = &response.capabilities;
    for expected in [
        pb::Capability::MultiSession,
        pb::Capability::Logs,
        pb::Capability::Screenshot,
        pb::Capability::ProgrammaticFocus,
        pb::Capability::KeyEvents,
        pb::Capability::AppControl,
        pb::Capability::ProbeShowing,
        pb::Capability::ProbePlayer,
        pb::Capability::ProbeDrm,
    ] {
        assert!(
            capabilities.contains(&(expected as i32)),
            "[{backend}] missing capability {expected:?}"
        );
    }
    assert!(
        !capabilities.contains(&(pb::Capability::DpadFocus as i32)),
        "[{backend}] web sessions must not advertise DpadFocus"
    );
    let device = response.device.as_ref().expect("device info");
    assert!(device.screen_width_px > 0, "[{backend}] device: {device:?}");
    let session_id = response.session_id.clone();
    assert_eq!(harness.manager.session_count(), 1);

    let mut web = Driver::open(&mut harness.client, &session_id).await;

    // --- basic actions -----------------------------------------------------
    // The document root is a valid CSS target too: `body` must be found even
    // though it has no `body` ancestor in the collected element list.
    web.check_visible(css("body"), 2_000).await;
    web.check_visible(css("#fixture-title"), 2_000).await;
    web.run_ok(
        body(action(pb::ActionType::Click, Some(css("#click-button")))),
        2_000,
    )
    .await;
    web.text_is(css("#click-result"), "clicked").await;

    // --- text entry through framework-style listeners ----------------------
    let mut replace = action(pb::ActionType::Type, Some(css("#replace-input")));
    replace.text = "new".to_string();
    let result = web.run_ok(body(replace), 2_000).await;
    assert_eq!(result.observed_text, "new");
    web.text_is(css("#replace-state"), "input=new events=input,change")
        .await;

    let mut append = action(pb::ActionType::Append, Some(css("#append-input")));
    append.text = "x".to_string();
    let result = web.run_ok(body(append), 2_000).await;
    assert_eq!(result.observed_text, "oldx");
    web.text_is(css("#append-state"), "input=oldx events=input,change")
        .await;

    let clear = action(pb::ActionType::Clear, Some(css("#clear-input")));
    let result = web.run_ok(body(clear), 2_000).await;
    assert_eq!(result.observed_text, "");
    web.text_is(css("#clear-state"), "input= events=input,change")
        .await;

    let mut readonly = action(pb::ActionType::Type, Some(css("#readonly-input")));
    readonly.text = "x".to_string();
    web.run_expect(body(readonly), 600, pb::ErrorCode::NotInteractable)
        .await;

    // --- long press --------------------------------------------------------
    let mut hold = action(pb::ActionType::LongPress, Some(css("#long-press-button")));
    hold.duration_ms = 700;
    web.run_ok(body(hold), 2_000).await;
    web.text_is(css("#long-press-result"), "long").await;

    // --- states: hidden, disabled, obscured --------------------------------
    web.run_ok(
        check_body(pb::CheckKind::Hidden, css("#hidden-panel"), "", 0),
        500,
    )
    .await;
    web.check_fails(pb::CheckKind::Visible, css("#hidden-panel"), "", 400)
        .await;
    web.run_ok(
        check_body(pb::CheckKind::Disabled, css("#disabled-button"), "", 0),
        500,
    )
    .await;
    web.check_fails(pb::CheckKind::Enabled, css("#disabled-button"), "", 400)
        .await;

    let result = web
        .run_expect(
            body(action(pb::ActionType::Click, Some(css("#disabled-button")))),
            400,
            pb::ErrorCode::NotInteractable,
        )
        .await;
    assert_eq!(
        error_of(&result).details.get("reason").map(String::as_str),
        Some("disabled")
    );

    let result = web
        .run_expect(
            body(action(pb::ActionType::Click, Some(css("#obscured-button")))),
            400,
            pb::ErrorCode::NotInteractable,
        )
        .await;
    let error = error_of(&result);
    assert_eq!(
        error.details.get("reason").map(String::as_str),
        Some("obscured")
    );
    assert_eq!(
        error.details.get("obscured_by").map(String::as_str),
        Some("div#obscurer")
    );

    // --- delayed element (auto-wait) ---------------------------------------
    web.check_visible(css("#delayed-box"), 3_000).await;
    web.text_is(css("#delayed-box"), "delayed-ready").await;

    // --- select ------------------------------------------------------------
    let mut pick = action(pb::ActionType::Select, Some(css("#fruit")));
    pick.text = "Banana".to_string();
    let result = web.run_ok(body(pick), 2_000).await;
    assert_eq!(result.observed_text, "banana");
    web.text_is(css("#fruit-state"), "value=banana").await;

    // --- selector strategies and counts ------------------------------------
    web.check_visible(text("fixture-marker-text"), 2_000).await;
    web.check_visible(xpath("//*[@id=\"click-button\"]"), 2_000)
        .await;
    let result = web
        .run_ok(
            check_body(pb::CheckKind::Count, css(".bullet"), "", 3),
            2_000,
        )
        .await;
    assert_eq!(result.observed_count, 3);
    let result = web
        .run_expect(
            check_body(pb::CheckKind::Count, css(".bullet"), "", 2),
            2_000,
            pb::ErrorCode::CheckFailed,
        )
        .await;
    let error = error_of(&result);
    assert_eq!(error.details.get("expected").map(String::as_str), Some("2"));
    assert_eq!(error.details.get("observed").map(String::as_str), Some("3"));
    assert_eq!(
        error.details.get("matched_count").map(String::as_str),
        Some("3")
    );

    // --- focus -------------------------------------------------------------
    web.run_ok(
        body(action(pb::ActionType::Focus, Some(css("#grid-5")))),
        2_000,
    )
    .await;
    web.run_ok(
        check_body(pb::CheckKind::Focused, css("#grid-5"), "", 0),
        500,
    )
    .await;
    web.text_is(css("#focus-state"), "grid-5").await;

    // --- key press (CDP key events on the focused field) -------------------
    let mut keys = action(pb::ActionType::Type, Some(css("#keys-input")));
    keys.text = "xy".to_string();
    web.run_ok(body(keys), 2_000).await;
    web.run_ok(
        pb::command::Body::KeyPress(pb::KeyPress {
            key: pb::RemoteKey::KeyBackspace as i32,
            repeat: 1,
            interval_ms: 0,
        }),
        2_000,
    )
    .await;
    web.text_is(css("#keys-input"), "x").await;

    // --- history back ------------------------------------------------------
    web.run_ok(
        body(action(pb::ActionType::Click, Some(css("#anchor-link")))),
        2_000,
    )
    .await;
    web.text_is(css("#hash-state"), "#two").await;
    web.run_ok(body(action(pb::ActionType::Back, None)), 2_000)
        .await;
    web.text_is(css("#hash-state"), "").await;

    // --- scrolling ---------------------------------------------------------
    let mut scroll = action(pb::ActionType::Scroll, None);
    scroll.direction = pb::Direction::Down as i32;
    scroll.count = 2;
    web.run_ok(body(scroll), 2_000).await;
    web.text_is(css("#window-scroll-state"), "scrolled").await;

    web.run_ok(
        body(action(
            pb::ActionType::ScrollTo,
            Some(css("#scroll-target")),
        )),
        5_000,
    )
    .await;
    web.check_visible(css("#scroll-target"), 500).await;

    // --- shadow contenteditable -------------------------------------------
    let mut shadow = action(pb::ActionType::Type, Some(css("#shadow-input")));
    shadow.text = "fresh".to_string();
    web.run_ok(body(shadow), 2_000).await;
    web.text_is(css("#shadow-input"), "fresh").await;
    web.run_ok(
        check_body(pb::CheckKind::Focused, css("#shadow-input"), "", 0),
        500,
    )
    .await;
    web.text_contains(css("#shadow-state"), "fresh").await;

    // --- app control (reload) ----------------------------------------------
    web.run_ok(
        pb::command::Body::AppControl(pb::AppControl {
            op: pb::AppOp::Restart as i32,
            clear_data: false,
            app_id: String::new(),
        }),
        5_000,
    )
    .await;
    web.text_is(css("#click-result"), "-").await;
    web.text_is(css("#replace-state"), "-").await;

    // --- screenshots (in-band + out-of-band) -------------------------------
    let shot = web
        .run_ok(
            pb::command::Body::Screenshot(pb::Screenshot {
                label: "fixture".to_string(),
            }),
            5_000,
        )
        .await;
    assert!(!shot.screenshot_png.is_empty(), "in-band screenshot bytes");
    let (width, height) = png_dimensions(&shot.screenshot_png).expect("PNG header");
    assert!(width > 0 && height > 0, "PNG dimensions {width}x{height}");

    let out_of_band = harness.capture_screenshot(&session_id).await;
    assert!(
        out_of_band.error.is_none(),
        "capture: {:?}",
        out_of_band.error
    );
    assert!(!out_of_band.png.is_empty(), "out-of-band screenshot bytes");
    assert!(out_of_band.width > 0 && out_of_band.height > 0);

    // --- console logs ------------------------------------------------------
    let mut log_client = harness.client.clone();
    let mut logs = log_client
        .stream_logs(harness.request_with_session(
            &session_id,
            pb::LogRequest {
                min_level: pb::LogLevel::Debug as i32,
            },
        ))
        .await
        .expect("stream logs rpc")
        .into_inner();
    web.run_ok(
        body(action(pb::ActionType::Click, Some(css("#log-button")))),
        2_000,
    )
    .await;
    let entry = tokio::time::timeout(Duration::from_secs(15), async {
        while let Some(message) = logs.message().await.expect("log stream") {
            if message.message.contains("fixture-log-message") {
                return message;
            }
        }
        panic!("log stream ended before the fixture message");
    })
    .await
    .expect("fixture log entry");
    assert_eq!(
        entry.level,
        pb::LogLevel::Warn as i32,
        "log entry: {entry:?}"
    );
    assert_eq!(entry.source, "console", "log entry: {entry:?}");
    drop(logs);

    // --- cancellation ------------------------------------------------------
    let pending = web
        .send(
            body(action(pb::ActionType::Click, Some(css("#never-appears")))),
            30_000,
        )
        .await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let cancel = web
        .run_ok(
            pb::command::Body::Cancel(pb::Cancel {
                target_command_id: pending.clone(),
            }),
            0,
        )
        .await;
    assert!(cancel.ok);
    let cancelled = web.await_result(&pending).await;
    expect_code(&cancelled, pb::ErrorCode::Cancelled);

    // cancelling an unknown id is a PROTOCOL error on the cancel itself
    web.run_expect(
        pb::command::Body::Cancel(pb::Cancel {
            target_command_id: "no-such-command".to_string(),
        }),
        0,
        pb::ErrorCode::Protocol,
    )
    .await;

    // cancelling a finished command is PROTOCOL too
    let finished_id = web
        .send(
            body(action(pb::ActionType::Click, Some(css("#click-button")))),
            2_000,
        )
        .await;
    let finished = web.await_result(&finished_id).await;
    expect_ok(&finished);
    web.run_expect(
        pb::command::Body::Cancel(pb::Cancel {
            target_command_id: finished_id,
        }),
        0,
        pb::ErrorCode::Protocol,
    )
    .await;

    // --- multi-session + shutdown ------------------------------------------
    let second = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint: endpoint.clone(),
            app_url: String::new(),
            options: suite_options(backend, "index.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("second handshake");
    assert!(second.accepted, "second handshake: {:?}", second.error);
    assert_ne!(second.session_id, session_id);
    assert_eq!(harness.manager.session_count(), 2);
    // `devices check` flow: shutdown without ever opening the stream
    harness.shutdown(&second.session_id).await;
    assert_eq!(harness.manager.session_count(), 1);
    web.check_visible(css("#fixture-title"), 2_000).await;

    harness.shutdown(&web.session_id).await;
    let closed = web.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    assert_eq!(harness.manager.session_count(), 0);

    // --- TV session on the same fixture (D-pad focus) ----------------------
    let tv_session = harness
        .handshake(Handshake {
            platform: pb::Platform::Webos as i32,
            endpoint: endpoint.clone(),
            app_url: String::new(),
            options: suite_options(backend, "index.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("tv handshake");
    assert!(tv_session.accepted, "tv handshake: {:?}", tv_session.error);
    assert!(
        tv_session
            .capabilities
            .contains(&(pb::Capability::DpadFocus as i32)),
        "webos sessions advertise DpadFocus"
    );
    let mut tv = Driver::open(&mut harness.client, &tv_session.session_id).await;
    tv.run_ok(
        body(action(pb::ActionType::Click, Some(css("#grid-5")))),
        3_000,
    )
    .await;
    tv.text_is(css("#clicked-state"), "grid-5").await;
    tv.text_is(css("#focus-state"), "grid-5").await;
    tv.run_ok(
        body(action(pb::ActionType::Focus, Some(css("#grid-9")))),
        3_000,
    )
    .await;
    tv.run_ok(
        check_body(pb::CheckKind::Focused, css("#grid-9"), "", 0),
        500,
    )
    .await;
    let mut tv_scroll = action(pb::ActionType::Scroll, None);
    tv_scroll.direction = pb::Direction::Down as i32;
    tv_scroll.count = 2;
    tv.run_ok(body(tv_scroll), 3_000).await;
    harness.shutdown(&tv_session.session_id).await;
    let closed = tv.await_closed().await;
    assert_eq!(closed.reason, "shutdown");

    // --- element-container scrolling (second fixture, one page per Chrome) --
    let Some(mut scroll_chrome) = start_chrome("scroll.html").await else {
        panic!("Chromium disappeared mid-suite");
    };
    let scroll_endpoint = format!("ws://{}:{}", scroll_chrome.host, scroll_chrome.port);
    let scroll_session = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint: scroll_endpoint,
            app_url: String::new(),
            options: suite_options(backend, "scroll.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("scroll handshake");
    assert!(
        scroll_session.accepted,
        "scroll handshake: {:?}",
        scroll_session.error
    );
    let mut scrolling = Driver::open(&mut harness.client, &scroll_session.session_id).await;
    let mut container_scroll = action(pb::ActionType::Scroll, Some(css("#scroller")));
    container_scroll.direction = pb::Direction::Down as i32;
    container_scroll.count = 1;
    // The second browser is launched while the first suite is still warm;
    // Chrome for Testing occasionally needs longer than the old 2 s to serve
    // the static fixture under load. Let the connector's normal auto-wait do
    // its job instead of making the gate timing-dependent.
    scrolling.run_ok(body(container_scroll), 15_000).await;
    scrolling.text_is(css("#scroller-state"), "scrolled").await;
    // `scrollto` inside the list resolves the container as the primary
    // scrollable and walks it to the end.
    scrolling
        .run_ok(
            body(action(pb::ActionType::ScrollTo, Some(css("#inner-target")))),
            5_000,
        )
        .await;
    scrolling.check_visible(css("#inner-target"), 500).await;
    // `scroll` with a container selector honours the command timeout while it
    // waits for the element to appear (the fixture adds it 250 ms after click).
    scrolling
        .run_ok(
            body(action(
                pb::ActionType::Click,
                Some(css("#add-late-scroller")),
            )),
            2_000,
        )
        .await;
    let mut late_scroll = action(pb::ActionType::Scroll, Some(css("#late-scroller")));
    late_scroll.direction = pb::Direction::Down as i32;
    late_scroll.count = 1;
    scrolling.run_ok(body(late_scroll), 2_000).await;
    scrolling.text_is(css("#late-state"), "scrolled").await;
    let mut missing = action(pb::ActionType::Scroll, Some(css("#no-such-scroller")));
    missing.direction = pb::Direction::Down as i32;
    scrolling
        .run_expect(body(missing), 600, pb::ErrorCode::ElementNotFound)
        .await;
    harness.shutdown(&scroll_session.session_id).await;
    let closed = scrolling.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    scroll_chrome.kill().await;

    // --- launch mode (connector spawns Chromium) ---------------------------
    let launch_session = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint: "launch:headless".to_string(),
            app_url: fixture_url("index.html"),
            options: suite_options(backend, "").into_iter().take(1).collect(),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("launch handshake");
    assert!(
        launch_session.accepted,
        "launch handshake: {:?}",
        launch_session.error
    );
    assert_eq!(harness.manager.session_count(), 1);
    let mut launch = Driver::open(&mut harness.client, &launch_session.session_id).await;
    // The freshly launched page is about:blank, not the fixture.
    launch
        .check_fails(pb::CheckKind::Visible, css("#fixture-title"), "", 600)
        .await;
    launch
        .run_ok(
            pb::command::Body::AppControl(pb::AppControl {
                op: pb::AppOp::Launch as i32,
                clear_data: false,
                app_id: String::new(),
            }),
            10_000,
        )
        .await;
    launch
        .text_is(css("#fixture-title"), "Impresario web fixture")
        .await;
    launch
        .run_ok(
            body(action(pb::ActionType::Click, Some(css("#click-button")))),
            3_000,
        )
        .await;
    launch.text_is(css("#click-result"), "clicked").await;
    launch
        .run_ok(
            pb::command::Body::AppControl(pb::AppControl {
                op: pb::AppOp::Restart as i32,
                clear_data: false,
                app_id: String::new(),
            }),
            10_000,
        )
        .await;
    launch.text_is(css("#click-result"), "-").await;
    harness.shutdown(&launch_session.session_id).await;
    let closed = launch.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    assert_eq!(harness.manager.session_count(), 0);

    chrome.kill().await;
}

async fn run_locator_suite(backend: &str) {
    let Some(mut chrome) = start_chrome("locators.html").await else {
        eprintln!("skipping locator suite ({backend}): no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint: endpoint.clone(),
            app_url: String::new(),
            options: suite_options(backend, "locators.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("locator handshake rpc");
    assert!(
        response.accepted,
        "[{backend}] locator handshake rejected: {:?}",
        response.error
    );
    let session_id = response.session_id.clone();
    let mut web = Driver::open(&mut harness.client, &session_id).await;

    // Warm up through the legacy path: locator resolution only starts once the
    // fixture page is loaded and the inspector script is available.
    web.check_visible(css("#locator-title"), 5_000).await;

    // The canonical expression a scene cell carries.
    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator("role=button[name=\"Click me\"]")),
        )),
        5_000,
    )
    .await;
    web.run_ok(
        check_body(
            pb::CheckKind::TextEquals,
            locator("id=locator-result"),
            "clicked",
            0,
        ),
        2_000,
    )
    .await;

    // Native id.
    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator("id=locator-second")),
        )),
        5_000,
    )
    .await;
    web.text_is(css("#locator-result"), "second-clicked").await;

    // `data-testid`.
    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator("testid=locator-click")),
        )),
        5_000,
    )
    .await;
    web.text_is(css("#locator-result"), "clicked").await;

    // An ambiguous locator cannot silently pick an element for an action.
    let ambiguous = web
        .run_expect(
            body(action(pb::ActionType::Click, Some(locator("role=button")))),
            2_000,
            pb::ErrorCode::InvalidSelector,
        )
        .await;
    let count: usize = error_of(&ambiguous)
        .details
        .get("match_count")
        .and_then(|value| value.parse().ok())
        .expect("ambiguous match_count");
    assert!(count >= 2, "[{backend}] ambiguous match count {count}");

    // A non-zero selector index opts into one of several matches (0-based,
    // matching the legacy `findSafe` index).
    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator_index("role=button", 1)),
        )),
        5_000,
    )
    .await;
    web.text_is(css("#locator-result"), "second-clicked").await;

    // Shadow-DOM nodes are acquired by the same viewport snapshot.
    let mut shadow = action(
        pb::ActionType::Type,
        Some(locator("id=locator-shadow-input")),
    );
    shadow.text = "fresh".to_string();
    web.run_ok(body(shadow), 5_000).await;
    web.text_contains(css("#locator-shadow-state"), "fresh")
        .await;

    // Count polls the full match set, not just the first element.
    let counted = web
        .run_ok(
            check_body(
                pb::CheckKind::Count,
                locator("testid=locator-bullet"),
                "",
                3,
            ),
            2_000,
        )
        .await;
    assert_eq!(counted.observed_count, 3);
    let mismatch = web
        .run_expect(
            check_body(
                pb::CheckKind::Count,
                locator("testid=locator-bullet"),
                "",
                2,
            ),
            2_000,
            pb::ErrorCode::CheckFailed,
        )
        .await;
    let error = error_of(&mismatch);
    assert_eq!(error.details.get("expected").map(String::as_str), Some("2"));
    assert_eq!(error.details.get("observed").map(String::as_str), Some("3"));
    assert_eq!(
        error.details.get("matched_count").map(String::as_str),
        Some("3")
    );

    // Hidden succeeds immediately on zero matches; a resolved visible element
    // goes through the legacy hidden check and fails.
    let hidden_missing = web
        .run_ok(
            check_body(pb::CheckKind::Hidden, locator("id=locator-never"), "", 0),
            500,
        )
        .await;
    assert_eq!(hidden_missing.observed_text, "missing");
    assert_eq!(hidden_missing.observed_count, 0);
    web.run_expect(
        check_body(pb::CheckKind::Hidden, locator("id=locator-click"), "", 0),
        1_000,
        pb::ErrorCode::CheckFailed,
    )
    .await;

    // Ordinary checks surface an absent locator as CHECK_FAILED, so the scene
    // sees the assertion rather than a transport-level ELEMENT_NOT_FOUND.
    web.run_expect(
        check_body(pb::CheckKind::Visible, locator("id=locator-never"), "", 0),
        500,
        pb::ErrorCode::CheckFailed,
    )
    .await;

    // Probes resolve best-effort: a present element passes and a missing one
    // reports the claim as failed instead of erroring the command.
    let mut present = probe_body(
        pb::ProbeKind::Showing,
        locator("role=button[name=\"Click me\"]"),
    );
    if let pb::command::Body::Probe(probe) = &mut present {
        probe.claims = vec![claim("showing=present")];
    }
    let result = web.run_ok(present, 5_000).await;
    assert_eq!(
        verdict_state(&result, "showing=present"),
        pb::VerdictState::Pass,
        "[{backend}] present locator probe: {:?}",
        result.probe
    );

    let mut missing = probe_body(pb::ProbeKind::Showing, locator("id=locator-never"));
    if let pb::command::Body::Probe(probe) = &mut missing {
        probe.claims = vec![claim("showing=present")];
    }
    let result = web.run_ok(missing, 5_000).await;
    assert_eq!(
        verdict_state(&result, "showing=present"),
        pb::VerdictState::Fail,
        "[{backend}] missing locator probe: {:?}",
        result.probe
    );

    harness.shutdown(&session_id).await;
    let closed = web.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    chrome.kill().await;
}

/// INS-R7: same-origin iframe content is part of the one viewport snapshot.
/// Nested geometry is mapped into top-level coordinates, frame-local nodes
/// hang under their `<iframe>` element, locators/clicks/typing/focus work
/// across frames, and a coordinate tap descends into nested frames.
async fn run_frame_suite(backend: &str) {
    let Some(mut chrome) = start_chrome("frames.html").await else {
        eprintln!("skipping frame suite ({backend}): no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;
    let mut options = suite_options(backend, "frames.html");
    // Exercise the JS key fallback, which must target the helper's
    // frame-aware active element rather than the top document.
    options.push(("key_dispatch".to_string(), "js".to_string()));
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint: endpoint.clone(),
            app_url: String::new(),
            options,
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("frame handshake rpc");
    assert!(
        response.accepted,
        "[{backend}] frame handshake rejected: {:?}",
        response.error
    );
    let session_id = response.session_id.clone();
    let mut web = Driver::open(&mut harness.client, &session_id).await;
    // The fixture body holds only absolutely-positioned content, so it has
    // zero height; wait on a real top-level control instead.
    web.check_visible(css("#top-button"), 5_000).await;
    // Wait for both nested frame documents to load before snapshotting.
    web.check_visible(css("#deep-button"), 5_000).await;

    // --- snapshot: nesting, top-level geometry and raw.frame -------------
    let mut inspector = harness.inspector.clone();
    let request = harness.request_with_session(
        &session_id,
        pb::InspectorSnapshotRequest {
            include_raw: true,
            min_visible_fraction: 0.0,
            ..pb::InspectorSnapshotRequest::default()
        },
    );
    let snapshot = inspector
        .snapshot(request)
        .await
        .expect("frame snapshot rpc")
        .into_inner();
    assert!(!snapshot.truncated, "[{backend}] frame snapshot truncated");
    let by_id: std::collections::HashMap<u64, &pb::InspectorNode> =
        snapshot.nodes.iter().map(|node| (node.id, node)).collect();
    let find = |raw_id: &str| {
        snapshot
            .nodes
            .iter()
            .find(|node| node.raw_id == raw_id)
            .unwrap_or_else(|| panic!("[{backend}] snapshot is missing #{raw_id}"))
    };

    let deep = find("deep-button");
    let bounds = deep.bounds.as_ref().expect("deep bounds");
    // Outer content box starts at (115, 95); the nested frame content box
    // starts at (149, 269); the deep button sits at (20, 10) inside it.
    assert!(
        (bounds.x - 169.0).abs() < 2.0 && (bounds.y - 279.0).abs() < 2.0,
        "[{backend}] deep button mapped to ({}, {}), expected (169, 279)",
        bounds.x,
        bounds.y
    );
    assert!(
        (bounds.w - 120.0).abs() < 2.0 && (bounds.h - 36.0).abs() < 2.0,
        "[{backend}] deep button size {:?}",
        (bounds.w, bounds.h)
    );
    let inner = find("inner-button");
    let inner_bounds = inner.bounds.as_ref().expect("inner bounds");
    assert!(
        (inner_bounds.x - 155.0).abs() < 2.0 && (inner_bounds.y - 125.0).abs() < 2.0,
        "[{backend}] inner button mapped to ({}, {}), expected (155, 125)",
        inner_bounds.x,
        inner_bounds.y
    );

    let raw_of = |node: &pb::InspectorNode| -> serde_json::Value {
        serde_json::from_str(&node.raw)
            .unwrap_or_else(|error| panic!("[{backend}] raw payload for {}: {error}", node.raw_id))
    };
    assert_eq!(raw_of(find("deep-button"))["frame"].as_str(), Some("0/0"));
    assert_eq!(raw_of(find("inner-button"))["frame"].as_str(), Some("0"));
    assert!(
        raw_of(find("outer-frame")).get("frame").is_none(),
        "[{backend}] top-level iframe must not report a frame path"
    );

    // Frame-local nodes hang under their iframe element, and the ancestor
    // chain reaches the nested frame before the top-level frame.
    let mut parents = Vec::new();
    let mut parent_id = deep.parent_id;
    for _ in 0..32 {
        if parent_id == 0 {
            break;
        }
        let parent = by_id
            .get(&parent_id)
            .unwrap_or_else(|| panic!("[{backend}] deep button parent {parent_id} is missing"));
        parents.push(parent.raw_id.clone());
        parent_id = parent.parent_id;
    }
    let nested = parents
        .iter()
        .position(|id| id == "deep-frame")
        .unwrap_or_else(|| panic!("[{backend}] deep-frame missing from {parents:?}"));
    let outer = parents
        .iter()
        .position(|id| id == "outer-frame")
        .unwrap_or_else(|| panic!("[{backend}] outer-frame missing from {parents:?}"));
    assert!(
        nested < outer,
        "[{backend}] frame ancestry out of order: {parents:?}"
    );
    assert!(
        snapshot
            .nodes
            .iter()
            .all(|node| node.raw_id != "inner-offscreen"),
        "[{backend}] a frame viewport must prune its offscreen children"
    );

    // --- visibility, locator actions, focus and key dispatch -------------
    web.check_visible(css("#deep-button"), 5_000).await;
    web.run_ok(
        check_body(pb::CheckKind::Hidden, css("#inner-offscreen"), "", 0),
        2_000,
    )
    .await;

    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator("id=inner-button")),
        )),
        5_000,
    )
    .await;
    web.text_is(css("#inner-result"), "inner-clicked").await;

    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator("id=deep-button")),
        )),
        5_000,
    )
    .await;
    web.text_is(css("#deep-result"), "deep-clicked").await;

    let mut typed = action(pb::ActionType::Type, Some(locator("id=deep-input")));
    typed.text = "framed".to_string();
    web.run_ok(body(typed), 5_000).await;
    web.text_is(css("#deep-input"), "framed").await;

    web.run_ok(
        body(action(
            pb::ActionType::Focus,
            Some(locator("id=deep-input")),
        )),
        5_000,
    )
    .await;
    web.run_ok(
        check_body(pb::CheckKind::Focused, locator("id=deep-input"), "", 0),
        2_000,
    )
    .await;
    web.run_ok(
        pb::command::Body::KeyPress(pb::KeyPress {
            key: pb::RemoteKey::KeyNum5 as i32,
            repeat: 1,
            interval_ms: 100,
        }),
        5_000,
    )
    .await;
    web.text_is(css("#deep-result"), "key-53").await;

    // The inspector snapshot reports the deeply focused control.
    let request =
        harness.request_with_session(&session_id, pb::InspectorSnapshotRequest::default());
    let focused_snapshot = inspector
        .snapshot(request)
        .await
        .expect("focused frame snapshot")
        .into_inner();
    let focused = focused_snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .expect("focused node");
    assert_eq!(
        focused.raw_id, "deep-input",
        "[{backend}] focused node {:?}",
        focused.raw_id
    );

    // The completed locator actions scroll the inner frame, so take the
    // current top-level centre from this snapshot instead of hard-coding the
    // pre-action coordinates.
    let tap_node = focused_snapshot
        .nodes
        .iter()
        .find(|node| node.raw_id == "deep-tap")
        .expect("deep-tap in focused snapshot");
    let tap_bounds = tap_node.bounds.as_ref().expect("deep-tap bounds");
    let tap_x = tap_bounds.x + tap_bounds.w / 2.0;
    let tap_y = tap_bounds.y + tap_bounds.h / 2.0;

    // --- coordinate tap descends through both frames ---------------------
    // `deep-tap` is the second deep-frame button: only it writes
    // `tap-clicked`, so this is a positive control rather than observing the
    // earlier locator click.
    let request = harness.request_with_session(
        &session_id,
        pb::InspectorInputRequest {
            kind: pb::InspectorInputKind::Tap as i32,
            x: tap_x,
            y: tap_y,
            ..pb::InspectorInputRequest::default()
        },
    );
    let tapped = inspector
        .input(request)
        .await
        .expect("frame coordinate tap")
        .into_inner();
    assert!(tapped.ok, "[{backend}] coordinate tap failed: {tapped:?}");
    web.text_is(css("#deep-result"), "tap-clicked").await;

    harness.shutdown(&session_id).await;
    let closed = web.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    chrome.kill().await;
}

/// Flutter web Layer A: `Semantics(identifier:)` (ImpresarioTag) becomes a
/// pointer-events:none `flt-semantics` wrapper around the tappable child.
/// The snapshot exposes the wrapper's `testid` and the child's button role;
/// tapping the wrapper must hit the child the way a real pointer at the
/// wrapper's centre does.
async fn run_flutter_web_semantics_suite(backend: &str) {
    let Some(mut chrome) = start_chrome("flutter-semantics.html").await else {
        eprintln!(
            "skipping Flutter web semantics suite ({backend}): no Chromium found (set CHROME_BIN)"
        );
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint,
            app_url: String::new(),
            options: suite_options(backend, "flutter-semantics.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("flutter web semantics handshake rpc");
    assert!(
        response.accepted,
        "[{backend}] flutter web semantics handshake rejected: {:?}",
        response.error
    );
    let session_id = response.session_id.clone();
    let mut web = Driver::open(&mut harness.client, &session_id).await;
    // Wait for the fixture element rather than `body`: a freshly launched
    // Chromium page can still be on `about:blank`, whose body is visible
    // before the fixture document commits.
    web.check_visible(css("#flutter-button"), 5_000).await;

    let mut inspector = harness.inspector.clone();
    let snapshot = inspector
        .snapshot(
            harness.request_with_session(&session_id, pb::InspectorSnapshotRequest::default()),
        )
        .await
        .expect("flutter web semantics snapshot")
        .into_inner();
    assert!(
        snapshot.error.is_none(),
        "[{backend}] flutter snapshot error: {:?}",
        snapshot.error
    );
    assert!(
        snapshot
            .degraded
            .iter()
            .all(|entry| !entry.contains("FLUTTER_SEMANTICS_OFF")),
        "[{backend}] Flutter semantics reported off: {:?}",
        snapshot.degraded
    );
    let wrapper = snapshot
        .nodes
        .iter()
        .find(|node| node.test_id == "counter.increment")
        .unwrap_or_else(|| panic!("[{backend}] missing counter.increment node"));
    assert_eq!(
        wrapper.role, "generic",
        "[{backend}] Flutter web identifier wrapper role"
    );
    let child = snapshot
        .nodes
        .iter()
        .find(|node| node.parent_id == wrapper.id && node.role == "button")
        .unwrap_or_else(|| panic!("[{backend}] missing tappable child under wrapper"));
    assert_ne!(child.id, wrapper.id);

    let tapped = inspector
        .input(harness.request_with_session(
            &session_id,
            pb::InspectorInputRequest {
                kind: pb::InspectorInputKind::Tap as i32,
                node_id: wrapper.id,
                ..pb::InspectorInputRequest::default()
            },
        ))
        .await
        .expect("flutter wrapper tap")
        .into_inner();
    assert!(
        tapped.ok,
        "[{backend}] Flutter wrapper tap failed: {tapped:?}"
    );
    web.text_is(css("#flutter-result"), "tapped-1").await;

    let after = inspector
        .snapshot(
            harness.request_with_session(&session_id, pb::InspectorSnapshotRequest::default()),
        )
        .await
        .expect("flutter web post-tap snapshot")
        .into_inner();
    let value = after
        .nodes
        .iter()
        .find(|node| node.test_id == "counter.value")
        .unwrap_or_else(|| panic!("[{backend}] missing counter.value node"));
    assert_eq!(
        value.text, "Count: 1",
        "[{backend}] Flutter value did not update after the wrapper tap"
    );

    harness.shutdown(&session_id).await;
    let closed = web.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    chrome.kill().await;
}

/// INS-R3: the connector installs a CDP page binding and answers
/// `Inspector.Watch` from a connector-owned counter, without traversing the
/// DOM. A DOM mutation wakes the long-poll; an idle page times out.
async fn run_push_watch_suite(backend: &str) {
    let Some(mut chrome) = start_chrome("locators.html").await else {
        eprintln!("skipping push watch suite ({backend}): no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut options = suite_options(backend, "locators.html");
    options.push(("inspector_push".to_string(), "true".to_string()));
    let mut harness = Harness::start(None).await;
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint,
            app_url: String::new(),
            options,
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("push watch handshake rpc");
    assert!(
        response.accepted,
        "[{backend}] push watch handshake rejected: {:?}",
        response.error
    );
    let session_id = response.session_id.clone();
    let mut web = Driver::open(&mut harness.client, &session_id).await;

    // Warm up the legacy path, then take one snapshot: the snapshot injects
    // the ES5 observer that calls the binding. Wait for the fixture button so
    // a not-yet-committed `about:blank` document cannot satisfy the wait.
    web.check_visible(css("#locator-click"), 5_000).await;
    let mut inspector = harness.inspector.clone();
    let snapshot = inspector
        .snapshot(
            harness.request_with_session(&session_id, pb::InspectorSnapshotRequest::default()),
        )
        .await
        .expect("push watch snapshot")
        .into_inner();
    assert!(
        snapshot.error.is_none(),
        "[{backend}] push watch snapshot error: {:?}",
        snapshot.error
    );
    assert!(snapshot.rev > 0, "[{backend}] snapshot revision");

    // Drain load-time notifications so the click below is the only change.
    let mut after = 0_u64;
    let mut settled = false;
    for _ in 0..8 {
        let response = inspector
            .watch(harness.request_with_session(
                &session_id,
                pb::InspectorWatchRequest {
                    after_seq: after,
                    timeout_ms: 200,
                },
            ))
            .await
            .expect("push watch")
            .into_inner();
        assert!(
            response.push,
            "[{backend}] the raw backend must support Runtime.addBinding"
        );
        after = response.seq;
        if !response.changed {
            settled = true;
            break;
        }
    }
    assert!(settled, "[{backend}] the page never stopped changing");

    // A DOM mutation must wake the long-poll.
    web.run_ok(
        body(action(
            pb::ActionType::Click,
            Some(locator("id=locator-click")),
        )),
        5_000,
    )
    .await;
    let changed = inspector
        .watch(harness.request_with_session(
            &session_id,
            pb::InspectorWatchRequest {
                after_seq: after,
                timeout_ms: 2_000,
            },
        ))
        .await
        .expect("push watch after mutation")
        .into_inner();
    assert!(
        changed.push,
        "[{backend}] the raw backend must support Runtime.addBinding"
    );
    assert!(
        changed.changed,
        "[{backend}] the DOM mutation was not pushed (seq {after} -> {})",
        changed.seq
    );
    assert!(
        changed.seq > after,
        "[{backend}] the change sequence must grow"
    );

    harness.shutdown(&session_id).await;
    let closed = web.await_closed().await;
    assert_eq!(closed.reason, "shutdown");
    chrome.kill().await;
}

fn verdict_state(result: &pb::CommandResult, claim_id: &str) -> pb::VerdictState {
    let probe = result.probe.as_ref().expect("probe result");
    let verdict = probe
        .verdicts
        .iter()
        .find(|verdict| verdict.claim == claim_id)
        .unwrap_or_else(|| panic!("missing verdict for {claim_id}: {:?}", probe.verdicts));
    pb::VerdictState::try_from(verdict.verdict).expect("verdict enum")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn media_probes_collect_showing_player_and_drm_evidence() {
    let Some(mut chrome) = start_chrome("media.html").await else {
        eprintln!("skipping media probe fixture: no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint,
            app_url: String::new(),
            options: suite_options("raw", "media.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("handshake rpc");
    assert!(
        response.accepted,
        "handshake rejected: {:?}",
        response.error
    );
    for expected in [
        pb::Capability::ProbeShowing,
        pb::Capability::ProbePlayer,
        pb::Capability::ProbeDrm,
    ] {
        assert!(
            response.capabilities.contains(&(expected as i32)),
            "missing probe capability {expected:?}"
        );
    }
    let session_id = response.session_id.clone();
    let mut driver = Driver::open(&mut harness.client, &session_id).await;

    // Showing: DOM visibility plus non-uniform pixels in the region.
    let mut showing = probe_body(pb::ProbeKind::Showing, css("#video"));
    if let pb::command::Body::Probe(probe) = &mut showing {
        probe.claims = vec![
            claim("showing=present"),
            claim("showing.coverage>=5%"),
            claim("showing.decoded=true"),
        ];
        probe.require_decoded = true;
        probe.min_coverage = 0.05;
    }
    let result = driver.run_ok(showing, 5_000).await;
    let probe = result.probe.as_ref().expect("probe result");
    assert!(
        probe
            .evidence
            .iter()
            .any(|evidence| evidence.source == "html_media"),
        "media sample missing: {:?}",
        probe.evidence
    );
    assert!(
        probe
            .evidence
            .iter()
            .any(|evidence| evidence.source == "screenshot_region"),
        "screenshot coverage missing: {:?}",
        probe.evidence
    );
    assert_eq!(
        verdict_state(&result, "showing=present"),
        pb::VerdictState::Pass
    );
    assert_eq!(
        verdict_state(&result, "showing.decoded=true"),
        pb::VerdictState::Pass
    );
    assert_eq!(
        verdict_state(&result, "showing.coverage>=5%"),
        pb::VerdictState::Pass
    );

    // Player: actually advances while the sample window is open.
    let mut player = probe_body(pb::ProbeKind::Player, css("#video"));
    if let pb::command::Body::Probe(probe) = &mut player {
        probe.claims = vec![claim("state=Playing"), claim("drm.enabled=false")];
        probe.assertions = vec![
            assertion("position", ">", "0"),
            assertion("duration", ">", "1"),
            assertion("resolution", "=", "240"),
            assertion("muted", "=", "true"),
            assertion("error", "=", ""),
        ];
    }
    let result = driver.run_ok(player, 8_000).await;
    assert_eq!(
        verdict_state(&result, "state=Playing"),
        pb::VerdictState::Pass,
        "probe: {:?}",
        result.probe
    );
    assert_eq!(
        verdict_state(&result, "drm.enabled=false"),
        pb::VerdictState::Pass,
        "probe: {:?}",
        result.probe
    );
    let probe = result.probe.as_ref().expect("probe result");
    for property in ["position", "duration", "resolution", "muted", "error"] {
        let claim_id = format!("property.{property}");
        assert_eq!(
            verdict_state(&result, &claim_id),
            pb::VerdictState::Pass,
            "property {property} did not pass: {:?}",
            probe.verdicts
        );
    }

    // Audio-only element: the same Opus track must decode and report state.
    // A trusted click supplies user activation for the unmuted/autoplay policy.
    driver
        .run_ok(
            body(action(pb::ActionType::Click, Some(css("#start-audio")))),
            5_000,
        )
        .await;
    let mut audio = probe_body(pb::ProbeKind::Player, css("#audio"));
    if let pb::command::Body::Probe(probe) = &mut audio {
        probe.claims = vec![claim("state=Playing")];
        probe.assertions = vec![
            assertion("duration", ">", "1"),
            assertion("muted", "=", "true"),
        ];
    }
    let result = driver.run_ok(audio, 8_000).await;
    assert_eq!(
        verdict_state(&result, "state=Playing"),
        pb::VerdictState::Pass,
        "audio probe: {:?}",
        result.probe
    );
    assert!(
        result
            .probe
            .as_ref()
            .expect("probe result")
            .evidence
            .iter()
            .any(|evidence| evidence.source == "html_media"),
        "audio evidence missing"
    );

    // Image decode + source are separate evidence, not implied by visibility.
    let mut image = probe_body(pb::ProbeKind::Showing, css("#poster"));
    if let pb::command::Body::Probe(probe) = &mut image {
        probe.claims = vec![
            claim("showing=present"),
            claim("showing.decoded=true"),
            claim("showing.source~sample.png"),
        ];
        probe.require_decoded = true;
        probe.require_source = true;
    }
    let result = driver.run_ok(image, 5_000).await;
    assert_eq!(
        verdict_state(&result, "showing.decoded=true"),
        pb::VerdictState::Pass
    );
    assert_eq!(
        verdict_state(&result, "showing.source~sample.png"),
        pb::VerdictState::Pass
    );

    // A missing piece is a completed probe with a FAIL verdict, not a
    // transport error; the master applies the report status.
    let mut missing = probe_body(pb::ProbeKind::Player, css("#missing-video"));
    if let pb::command::Body::Probe(probe) = &mut missing {
        probe.claims = vec![claim("state=Playing")];
    }
    let result = driver.run_ok(missing, 3_000).await;
    assert_eq!(
        verdict_state(&result, "state=Playing"),
        pb::VerdictState::Fail
    );

    harness.shutdown(&session_id).await;
    chrome.kill().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn web_app_hook_supplies_authoritative_player_evidence() {
    let Some(mut chrome) = start_chrome("hook.html").await else {
        eprintln!("skipping web hook fixture: no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;
    let response = harness
        .handshake(Handshake {
            platform: pb::Platform::Web as i32,
            endpoint,
            app_url: String::new(),
            options: suite_options("raw", "hook.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("handshake rpc");
    assert!(
        response.accepted,
        "handshake rejected: {:?}",
        response.error
    );
    assert!(
        response
            .probe_sources
            .iter()
            .any(|source| source.source == "app_hook" && source.available),
        "app_hook not advertised: {:?}",
        response.probe_sources
    );
    let session_id = response.session_id.clone();
    let mut driver = Driver::open(&mut harness.client, &session_id).await;

    // Supply user activation so headless Chromium allows the muted video to
    // leave readyState=HAVE_CURRENT_DATA; the hook reports Playing only after
    // playback actually starts.
    driver
        .run_ok(
            body(action(pb::ActionType::Click, Some(css("#start-video")))),
            5_000,
        )
        .await;

    let mut player = probe_body(pb::ProbeKind::Player, css("#video"));
    if let pb::command::Body::Probe(probe) = &mut player {
        probe.claims = vec![claim("state=Playing"), claim("drm.enabled=false")];
        probe.assertions = vec![
            assertion("position", ">=", "0"),
            assertion("resolution", "=", "240"),
            assertion("muted", "=", "true"),
        ];
        probe.window_ms = 5_000;
    }
    let result = driver.run_ok(player, 8_000).await;
    let probe = result.probe.as_ref().expect("probe result");
    assert!(
        probe
            .evidence
            .iter()
            .any(|evidence| evidence.source == "app_hook"),
        "app_hook evidence missing: {:?}",
        probe.evidence
    );
    assert_eq!(
        verdict_state(&result, "state=Playing"),
        pb::VerdictState::Pass,
        "probe: {probe:?}"
    );
    for property in ["position", "resolution", "muted"] {
        assert_eq!(
            verdict_state(&result, &format!("property.{property}")),
            pb::VerdictState::Pass,
            "hook property {property} did not pass: {:?}",
            probe.verdicts
        );
    }

    harness.shutdown(&session_id).await;
    chrome.kill().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tizen_avplay_parser_and_source_health() {
    let Some(mut chrome) = start_chrome("tizen-avplay.html").await else {
        eprintln!("skipping Tizen AVPlay fixture: no Chromium found (set CHROME_BIN)");
        return;
    };
    let endpoint = format!("ws://{}:{}", chrome.host, chrome.port);
    let mut harness = Harness::start(None).await;
    let tizen = harness
        .handshake(Handshake {
            platform: pb::Platform::Tizen as i32,
            endpoint: endpoint.clone(),
            app_url: String::new(),
            options: suite_options("raw", "tizen-avplay.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("tizen handshake");
    assert!(tizen.accepted, "tizen handshake: {:?}", tizen.error);
    assert!(
        tizen
            .probe_sources
            .iter()
            .any(|source| source.source == "avplay_hook" && source.available),
        "Tizen must advertise AVPlay: {:?}",
        tizen.probe_sources
    );
    let mut driver = Driver::open(&mut harness.client, &tizen.session_id).await;
    let mut player = probe_body(pb::ProbeKind::Player, css("#player"));
    if let pb::command::Body::Probe(probe) = &mut player {
        probe.claims = vec![claim("state=Playing")];
        probe.assertions = vec![
            assertion("position", ">=", "12"),
            assertion("duration", ">", "100"),
            assertion("rate", "=", "1"),
        ];
    }
    let result = driver.run_ok(player, 5_000).await;
    assert_eq!(
        verdict_state(&result, "state=Playing"),
        pb::VerdictState::Pass,
        "probe: {:?}",
        result.probe
    );
    let probe = result.probe.as_ref().expect("probe result");
    assert!(
        probe
            .evidence
            .iter()
            .any(|evidence| evidence.source == "avplay_hook"),
        "AVPlay evidence missing: {:?}",
        probe.evidence
    );
    for property in ["position", "duration", "rate"] {
        assert_eq!(
            verdict_state(&result, &format!("property.{property}")),
            pb::VerdictState::Pass,
            "AVPlay property {property}: {:?}",
            probe.verdicts
        );
    }
    harness.shutdown(&tizen.session_id).await;

    // The Tizen-only AVPlay source must not be advertised to webOS.
    let webos = harness
        .handshake(Handshake {
            platform: pb::Platform::Webos as i32,
            endpoint,
            app_url: String::new(),
            options: suite_options("raw", "tizen-avplay.html"),
            token: None,
            protocol: "1.0.0".to_string(),
        })
        .await
        .expect("webos handshake");
    assert!(webos.accepted, "webos handshake: {:?}", webos.error);
    assert!(
        !webos
            .probe_sources
            .iter()
            .any(|source| source.source == "avplay_hook" && source.available),
        "webOS must not claim AVPlay: {:?}",
        webos.probe_sources
    );
    harness.shutdown(&webos.session_id).await;
    chrome.kill().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixture_suite_raw_backend() {
    run_fixture_suite("raw").await;
}

#[cfg(feature = "chromiumoxide-backend")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixture_suite_chromiumoxide_backend() {
    run_fixture_suite("chromiumoxide").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn locator_suite_raw_backend() {
    run_locator_suite("raw").await;
}

#[cfg(feature = "chromiumoxide-backend")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn locator_suite_chromiumoxide_backend() {
    run_locator_suite("chromiumoxide").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frame_suite_raw_backend() {
    run_frame_suite("raw").await;
}

#[cfg(feature = "chromiumoxide-backend")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frame_suite_chromiumoxide_backend() {
    run_frame_suite("chromiumoxide").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn flutter_web_semantics_suite_raw_backend() {
    run_flutter_web_semantics_suite("raw").await;
}

#[cfg(feature = "chromiumoxide-backend")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn flutter_web_semantics_suite_chromiumoxide_backend() {
    run_flutter_web_semantics_suite("chromiumoxide").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn push_watch_reports_page_changes() {
    run_push_watch_suite("raw").await;
}

// ---------------------------------------------------------------------------
// auth + protocol error mapping (no Chromium required)
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn auth_and_rpc_error_mapping() {
    let mut harness = Harness::start(Some("s3cret")).await;

    let spec = |endpoint: &str,
                platform: i32,
                protocol: &str,
                token: Option<&str>,
                options: Vec<(String, String)>| Handshake {
        platform,
        endpoint: endpoint.to_string(),
        app_url: String::new(),
        options,
        token: token.map(str::to_string),
        protocol: protocol.to_string(),
    };

    // Missing token.
    let status = harness
        .handshake(spec(
            "ws://127.0.0.1:1",
            pb::Platform::Web as i32,
            "1.0.0",
            None,
            vec![],
        ))
        .await
        .expect_err("missing token");
    assert_eq!(status.code(), tonic::Code::Unauthenticated);

    // Wrong token.
    let status = harness
        .handshake(spec(
            "ws://127.0.0.1:1",
            pb::Platform::Web as i32,
            "1.0.0",
            Some("wrong"),
            vec![],
        ))
        .await
        .expect_err("wrong token");
    assert_eq!(status.code(), tonic::Code::Unauthenticated);

    // Right token, unreachable endpoint: accepted=false + DEVICE_UNAVAILABLE.
    let response = harness
        .handshake(spec(
            "ws://127.0.0.1:1",
            pb::Platform::Web as i32,
            "1.0.0",
            Some("s3cret"),
            vec![],
        ))
        .await
        .expect("handshake rpc");
    assert!(!response.accepted);
    assert_eq!(
        response.error.as_ref().expect("error").code,
        pb::ErrorCode::DeviceUnavailable as i32
    );

    // Incompatible protocol major.
    let response = harness
        .handshake(spec(
            "ws://127.0.0.1:1",
            pb::Platform::Web as i32,
            "2.0.0",
            Some("s3cret"),
            vec![],
        ))
        .await
        .expect("handshake rpc");
    assert!(!response.accepted);
    assert_eq!(
        response.error.as_ref().expect("error").code,
        pb::ErrorCode::Protocol as i32
    );

    // Unsupported platform.
    let response = harness
        .handshake(spec(
            "ws://127.0.0.1:1",
            pb::Platform::Android as i32,
            "1.0.0",
            Some("s3cret"),
            vec![],
        ))
        .await
        .expect("handshake rpc");
    assert!(!response.accepted);
    assert_eq!(
        response.error.as_ref().expect("error").code,
        pb::ErrorCode::Protocol as i32
    );

    // Malformed documented option.
    let response = harness
        .handshake(spec(
            "ws://127.0.0.1:1",
            pb::Platform::Web as i32,
            "1.0.0",
            Some("s3cret"),
            vec![("cdp_backend".to_string(), "bogus".to_string())],
        ))
        .await
        .expect("handshake rpc");
    assert!(!response.accepted);
    assert_eq!(
        response.error.as_ref().expect("error").code,
        pb::ErrorCode::Protocol as i32
    );

    // Session without session-id metadata (auth passes first: the token is
    // attached, mirroring the master).
    {
        let mut client = harness.client.clone();
        let (_commands, receiver) = mpsc::channel::<pb::Command>(1);
        let mut request = Request::new(ReceiverStream::new(receiver));
        request
            .metadata_mut()
            .insert("x-impresario-token", "s3cret".parse().expect("token"));
        let status = client
            .session(request)
            .await
            .expect_err("missing session id");
        assert_eq!(status.code(), tonic::Code::InvalidArgument);
    }

    // Session with an unknown id (token attached).
    {
        let mut client = harness.client.clone();
        let (_commands, receiver) = mpsc::channel::<pb::Command>(1);
        let mut request = Request::new(ReceiverStream::new(receiver));
        request
            .metadata_mut()
            .insert("x-impresario-session-id", "session-99".parse().expect("id"));
        request
            .metadata_mut()
            .insert("x-impresario-token", "s3cret".parse().expect("token"));
        let status = client.session(request).await.expect_err("unknown session");
        assert_eq!(status.code(), tonic::Code::NotFound);
    }

    // StreamLogs with an unknown id.
    {
        let mut client = harness.client.clone();
        let mut request = Request::new(pb::LogRequest {
            min_level: pb::LogLevel::Debug as i32,
        });
        request
            .metadata_mut()
            .insert("x-impresario-session-id", "session-99".parse().expect("id"));
        request
            .metadata_mut()
            .insert("x-impresario-token", "s3cret".parse().expect("token"));
        let status = client
            .stream_logs(request)
            .await
            .expect_err("unknown session");
        assert_eq!(status.code(), tonic::Code::NotFound);
    }

    // CaptureScreenshot without metadata.
    {
        let mut client = harness.client.clone();
        let mut request = Request::new(pb::ScreenshotRequest {});
        request
            .metadata_mut()
            .insert("x-impresario-token", "s3cret".parse().expect("token"));
        let status = client
            .capture_screenshot(request)
            .await
            .expect_err("missing session id");
        assert_eq!(status.code(), tonic::Code::InvalidArgument);
    }

    // Inspector RPCs share the Agent token and session-id contract.
    {
        let mut client = harness.inspector.clone();
        let status = client
            .snapshot(pb::InspectorSnapshotRequest::default())
            .await
            .expect_err("inspector requires the token");
        assert_eq!(status.code(), tonic::Code::Unauthenticated);
    }
    {
        let mut client = harness.inspector.clone();
        let mut request = Request::new(pb::InspectorSnapshotRequest::default());
        request
            .metadata_mut()
            .insert("x-impresario-token", "s3cret".parse().expect("token"));
        let status = client
            .snapshot(request)
            .await
            .expect_err("inspector requires a session id");
        assert_eq!(status.code(), tonic::Code::InvalidArgument);
    }
    {
        let mut client = harness.inspector.clone();
        let mut request = Request::new(pb::InspectorSnapshotRequest::default());
        request
            .metadata_mut()
            .insert("x-impresario-session-id", "session-99".parse().expect("id"));
        request
            .metadata_mut()
            .insert("x-impresario-token", "s3cret".parse().expect("token"));
        let status = client
            .snapshot(request)
            .await
            .expect_err("unknown inspector session");
        assert_eq!(status.code(), tonic::Code::NotFound);
    }

    // Shutdown of an unknown session is idempotent (decision I-36).
    harness.shutdown("session-42").await;
    assert_eq!(harness.manager.session_count(), 0);
}
