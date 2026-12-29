//! `RawCdpBackend`: JSON-RPC over a CDP websocket via `tokio-tungstenite`
//! (spec 10.3): request/response correlation by id, per-call timeout, events
//! dispatched to listeners. Only the methods of spec 10.3 are used — no
//! `Target.*` and no newer optional methods.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use base64::Engine as _;
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;

use super::{
    BackendError, BindingEvent, CdpBackend, ConsoleEvent, ConsoleLevel, KeyEvent, KeyEventType,
    MouseEvent,
};
use crate::errors::ConnectorError;

/// Connect + enable budget.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Per-call CDP timeout (a hung page must not hold the executor forever; the
/// command deadline is still enforced on top by the polling loops).
const CALL_TIMEOUT: Duration = Duration::from_secs(10);

/// Console/log broadcast depth.
const CONSOLE_CAPACITY: usize = 512;

/// Page binding broadcast depth (INS-R3 change notifications).
const BINDING_CAPACITY: usize = 128;

struct RawState {
    next_id: AtomicU64,
    write: mpsc::Sender<Message>,
    pending: Mutex<HashMap<u64, oneshot::Sender<Result<Value, BackendError>>>>,
    closed: Mutex<Option<String>>,
    console: broadcast::Sender<ConsoleEvent>,
    binding: broadcast::Sender<BindingEvent>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl RawState {
    fn is_closed(&self) -> Option<String> {
        lock(&self.closed).clone()
    }

    fn fail_all(&self, reason: &str) {
        {
            let mut closed = lock(&self.closed);
            if closed.is_none() {
                *closed = Some(reason.to_string());
            }
        }
        let pending = {
            let mut pending = lock(&self.pending);
            std::mem::take(&mut *pending)
        };
        for (_, sender) in pending {
            let _ = sender.send(Err(BackendError::device_unavailable(reason.to_string())));
        }
    }
}

/// The raw websocket backend.
pub struct RawCdpBackend {
    state: Arc<RawState>,
    /// Shared with the `chromiumoxide` backend (tests parameterise on it).
    pub call_timeout: Duration,
    reader: JoinHandle<()>,
    writer: JoinHandle<()>,
}

impl Drop for RawCdpBackend {
    fn drop(&mut self) {
        // Cancellation safety: dropping a backend (for example when a WebView
        // connect times out) must stop the socket pumps, not leave them
        // owning the connection until the peer closes.
        self.reader.abort();
        self.writer.abort();
        self.state.fail_all("the CDP backend was dropped");
    }
}

impl RawCdpBackend {
    /// Connect, start the read/write pumps and enable the required domains
    /// (`Runtime`, `Log`, `Page`; spec 10.3).
    pub async fn connect(ws_url: &str) -> Result<Self, BackendError> {
        let connected =
            tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(ws_url))
                .await
                .map_err(|_| {
                    BackendError::device_unavailable(format!("connecting to {ws_url} timed out"))
                })?;
        let (stream, _response) = connected.map_err(|error| {
            BackendError::device_unavailable(format!("cannot open {ws_url}: {error}"))
        })?;
        let (mut sink, mut source) = stream.split();

        let (write_tx, mut write_rx) = mpsc::channel::<Message>(64);
        let (console_tx, _) = broadcast::channel(CONSOLE_CAPACITY);
        let (binding_tx, _) = broadcast::channel(BINDING_CAPACITY);
        let state = Arc::new(RawState {
            next_id: AtomicU64::new(0),
            write: write_tx,
            pending: Mutex::new(HashMap::new()),
            closed: Mutex::new(None),
            console: console_tx,
            binding: binding_tx,
        });

        let writer_state = state.clone();
        let writer = tokio::spawn(async move {
            while let Some(message) = write_rx.recv().await {
                if let Err(error) = sink.send(message).await {
                    writer_state.fail_all(&format!("CDP write failed: {error}"));
                    break;
                }
            }
        });

        let reader_state = state.clone();
        let reader = tokio::spawn(async move {
            while let Some(message) = source.next().await {
                match message {
                    Ok(Message::Text(text)) => handle_text(&reader_state, text.as_str()),
                    Ok(Message::Close(frame)) => {
                        let reason = frame.map_or_else(
                            || "closed by the device".to_string(),
                            |frame| format!("closed by the device: {}", frame.reason),
                        );
                        reader_state.fail_all(&reason);
                        break;
                    }
                    Ok(_) => {}
                    Err(error) => {
                        reader_state.fail_all(&format!("CDP read failed: {error}"));
                        break;
                    }
                }
            }
        });

        let backend = Self {
            state,
            call_timeout: CALL_TIMEOUT,
            reader,
            writer,
        };
        // Runtime is required for every caller. Log and Page are optional on
        // embedded WebViews (Android WebView, INS-R7), where an unsupported
        // domain must not prevent the Runtime-backed inspector bridge.
        if let Err(error) = backend.call("Runtime.enable", json!({})).await {
            backend.reader.abort();
            backend.writer.abort();
            return Err(BackendError::device_unavailable(format!(
                "Runtime.enable failed on {ws_url}: {error}"
            )));
        }
        for method in ["Log.enable", "Page.enable"] {
            if let Err(error) = backend.call(method, json!({})).await {
                if error.code != impresario_core::command::WireErrorCode::UnsupportedAction {
                    backend.reader.abort();
                    backend.writer.abort();
                    return Err(BackendError::device_unavailable(format!(
                        "{method} failed on {ws_url}: {error}"
                    )));
                }
            }
        }
        Ok(backend)
    }

    /// One JSON-RPC call: correlate the reply by id, enforce the per-call
    /// timeout, surface `-32601` as `UNSUPPORTED_ACTION`.
    pub async fn call(&self, method: &str, params: Value) -> Result<Value, BackendError> {
        self.call_with_timeout(method, params, self.call_timeout)
            .await
    }

    /// [`Self::call`] with an explicit reply budget (Tizen key handlers can
    /// block the reply for longer than [`CALL_TIMEOUT`]).
    pub async fn call_with_timeout(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, BackendError> {
        if let Some(reason) = self.state.is_closed() {
            return Err(BackendError::device_unavailable(format!(
                "the CDP connection is closed: {reason}"
            )));
        }
        let id = self.state.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let (sender, receiver) = oneshot::channel();
        lock(&self.state.pending).insert(id, sender);
        let payload = json!({ "id": id, "method": method, "params": params });
        if self
            .state
            .write
            .send(Message::text(payload.to_string()))
            .await
            .is_err()
        {
            lock(&self.state.pending).remove(&id);
            return Err(BackendError::device_unavailable(
                "the CDP write channel is closed".to_string(),
            ));
        }
        match tokio::time::timeout(timeout, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(BackendError::device_unavailable(
                self.state
                    .is_closed()
                    .unwrap_or_else(|| "the CDP connection ended".to_string()),
            )),
            Err(_) => {
                lock(&self.state.pending).remove(&id);
                Err(BackendError::timeout(format!(
                    "CDP method {method} did not answer within {} ms",
                    timeout.as_millis()
                )))
            }
        }
    }
}

/// CDP `Input.dispatchKeyEvent` parameters for one resolved key event.
fn key_params(event: &KeyEvent) -> Value {
    let mut params = json!({
        "type": event.kind.as_str(),
        "key": event.key.clone(),
        "code": event.code.clone(),
        "windowsVirtualKeyCode": event.windows_vk,
        "nativeVirtualKeyCode": event.native_vk,
    });
    if let (KeyEventType::KeyDown, Some(text), Some(map)) =
        (event.kind, event.text.as_ref(), params.as_object_mut())
    {
        map.insert("text".to_string(), Value::String(text.clone()));
        map.insert("unmodifiedText".to_string(), Value::String(text.clone()));
    }
    params
}

fn handle_text(state: &Arc<RawState>, text: &str) {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        tracing::debug!("ignoring a non-JSON CDP frame");
        return;
    };
    if let Some(id) = value.get("id").and_then(Value::as_u64) {
        let waiter = lock(&state.pending).remove(&id);
        if let Some(sender) = waiter {
            let result = if let Some(error) = value.get("error") {
                let code = error.get("code").and_then(Value::as_i64).unwrap_or(0);
                let message = error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown error");
                if code == -32601 {
                    Err(BackendError::unsupported(format!(
                        "the device does not support this CDP method (error {code}: {message})"
                    )))
                } else {
                    Err(BackendError::internal(format!(
                        "CDP error {code}: {message}"
                    )))
                }
            } else {
                Ok(value.get("result").cloned().unwrap_or(Value::Null))
            };
            let _ = sender.send(result);
        }
        return;
    }
    let Some(method) = value.get("method").and_then(Value::as_str) else {
        return;
    };
    let params = value.get("params").cloned().unwrap_or(Value::Null);
    match method {
        "Runtime.consoleAPICalled" => {
            let level = console_level(params.get("type").and_then(Value::as_str).unwrap_or("log"));
            let message = console_message(&params);
            let _ = state.console.send(ConsoleEvent {
                level,
                source: "console".to_string(),
                message,
            });
        }
        "Log.entryAdded" => {
            let entry = params.get("entry").cloned().unwrap_or(Value::Null);
            let level = console_level(entry.get("level").and_then(Value::as_str).unwrap_or("info"));
            let message = entry
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let source = entry
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or("log")
                .to_string();
            let _ = state.console.send(ConsoleEvent {
                level,
                source,
                message,
            });
        }
        "Runtime.bindingCalled" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if !name.is_empty() {
                let payload = params
                    .get("payload")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let _ = state.binding.send(BindingEvent { name, payload });
            }
        }
        "Inspector.detached" => {
            let reason = params
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("detached");
            state.fail_all(&format!("detached: {reason}"));
        }
        _ => {}
    }
}

fn console_level(kind: &str) -> ConsoleLevel {
    match kind {
        "warning" | "warn" => ConsoleLevel::Warn,
        "error" | "assert" => ConsoleLevel::Error,
        "info" => ConsoleLevel::Info,
        _ => ConsoleLevel::Debug,
    }
}

fn console_message(params: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(args) = params.get("args").and_then(Value::as_array) {
        for arg in args {
            parts.push(console_value(arg));
        }
    }
    parts.join(" ")
}

fn console_value(arg: &Value) -> String {
    if let Some(value) = arg.get("value") {
        if let Some(text) = value.as_str() {
            return text.to_string();
        }
        return value.to_string();
    }
    if let Some(description) = arg.get("description").and_then(Value::as_str) {
        return description.to_string();
    }
    if let Some(raw) = arg.get("unserializableValue").and_then(Value::as_str) {
        return raw.to_string();
    }
    arg.get("type")
        .and_then(Value::as_str)
        .unwrap_or("undefined")
        .to_string()
}

fn exception_summary(result: &Value) -> Option<String> {
    let details = result.get("exceptionDetails")?;
    let text = details.get("text").and_then(Value::as_str).unwrap_or("");
    let description = details
        .get("exception")
        .and_then(|exception| exception.get("description"))
        .and_then(Value::as_str)
        .unwrap_or("");
    Some(if description.is_empty() {
        text.to_string()
    } else {
        description.to_string()
    })
}

#[async_trait::async_trait]
impl CdpBackend for RawCdpBackend {
    async fn evaluate(&self, expression: &str) -> Result<Value, BackendError> {
        let result = self
            .call(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "returnByValue": true,
                    "awaitPromise": true,
                }),
            )
            .await?;
        if let Some(summary) = exception_summary(&result) {
            return Err(BackendError::internal(format!(
                "the page raised an exception: {summary}"
            )));
        }
        Ok(result
            .get("result")
            .and_then(|inner| inner.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    async fn dispatch_key(&self, event: &KeyEvent) -> Result<(), BackendError> {
        self.call("Input.dispatchKeyEvent", key_params(event))
            .await?;
        Ok(())
    }

    async fn dispatch_key_with_timeout(
        &self,
        event: &KeyEvent,
        timeout: Duration,
    ) -> Result<(), BackendError> {
        self.call_with_timeout("Input.dispatchKeyEvent", key_params(event), timeout)
            .await?;
        Ok(())
    }

    async fn dispatch_mouse(&self, event: &MouseEvent) -> Result<(), BackendError> {
        self.call(
            "Input.dispatchMouseEvent",
            json!({
                "type": event.kind.as_str(),
                "x": event.x,
                "y": event.y,
                "button": event.button,
                "buttons": event.buttons,
                "clickCount": event.click_count,
            }),
        )
        .await?;
        Ok(())
    }

    async fn insert_text(&self, text: &str) -> Result<(), BackendError> {
        self.call("Input.insertText", json!({ "text": text }))
            .await?;
        Ok(())
    }

    async fn screenshot(&self) -> Result<Vec<u8>, BackendError> {
        let result = self
            .call("Page.captureScreenshot", json!({ "format": "png" }))
            .await?;
        let data = result
            .get("data")
            .and_then(Value::as_str)
            .ok_or_else(|| BackendError::internal("Page.captureScreenshot returned no data"))?;
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|error| BackendError::internal(format!("invalid screenshot base64: {error}")))
    }

    async fn navigate(&self, url: &str) -> Result<(), BackendError> {
        let result = self.call("Page.navigate", json!({ "url": url })).await?;
        if let Some(error_text) = result.get("errorText").and_then(Value::as_str) {
            if !error_text.is_empty() {
                return Err(BackendError::device_unavailable(format!(
                    "navigation to {url} failed: {error_text}"
                )));
            }
        }
        Ok(())
    }

    async fn reload(&self) -> Result<(), BackendError> {
        self.call("Page.reload", json!({})).await?;
        Ok(())
    }

    fn console_events(
        &self,
    ) -> std::pin::Pin<Box<dyn futures::Stream<Item = ConsoleEvent> + Send>> {
        Box::pin(
            tokio_stream::wrappers::BroadcastStream::new(self.state.console.subscribe())
                .filter_map(|event| async move { event.ok() }),
        )
    }

    async fn add_binding(&self, name: &str) -> Result<(), BackendError> {
        self.call("Runtime.addBinding", json!({ "name": name }))
            .await?;
        Ok(())
    }

    fn binding_events(
        &self,
    ) -> std::pin::Pin<Box<dyn futures::Stream<Item = BindingEvent> + Send>> {
        Box::pin(
            tokio_stream::wrappers::BroadcastStream::new(self.state.binding.subscribe())
                .filter_map(|event| async move { event.ok() }),
        )
    }

    async fn close(&self) {
        self.reader.abort();
        self.writer.abort();
        self.state.fail_all("the session closed the connection");
    }
}

/// Map a backend error onto a connector error (identity for the shared codes).
#[must_use]
pub fn backend_error(error: BackendError) -> ConnectorError {
    ConnectorError::new(error.code, error.message)
}

impl From<BackendError> for ConnectorError {
    fn from(error: BackendError) -> Self {
        backend_error(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn console_levels_map() {
        assert_eq!(console_level("warning"), ConsoleLevel::Warn);
        assert_eq!(console_level("error"), ConsoleLevel::Error);
        assert_eq!(console_level("info"), ConsoleLevel::Info);
        assert_eq!(console_level("log"), ConsoleLevel::Debug);
    }

    #[test]
    fn console_arguments_render() {
        let params = json!({"args": [
            {"type": "string", "value": "hello"},
            {"type": "number", "value": 42},
            {"type": "object", "description": "Object"},
            {"type": "number", "unserializableValue": "NaN"}
        ]});
        assert_eq!(console_message(&params), "hello 42 Object NaN");
    }

    #[test]
    fn exception_summary_prefers_descriptions() {
        let plain = json!({"exceptionDetails": {"text": "Uncaught"}});
        assert_eq!(exception_summary(&plain).as_deref(), Some("Uncaught"));
        let rich = json!({"exceptionDetails": {"text": "Uncaught", "exception": {"description": "Error: boom"}}});
        assert_eq!(exception_summary(&rich).as_deref(), Some("Error: boom"));
        assert_eq!(exception_summary(&json!({})), None);
    }

    #[test]
    fn backend_errors_keep_codes() {
        use impresario_core::command::WireErrorCode;
        let error = BackendError::unsupported("no such method");
        assert_eq!(error.code, WireErrorCode::UnsupportedAction);
        let converted: ConnectorError = error.into();
        assert_eq!(converted.code, WireErrorCode::UnsupportedAction);
        assert_eq!(converted.message, "no such method");
    }

    fn test_state() -> (Arc<RawState>, broadcast::Receiver<BindingEvent>) {
        let (write, _write_rx) = mpsc::channel(1);
        let (console, _console_rx) = broadcast::channel(1);
        let (binding, binding_rx) = broadcast::channel(4);
        (
            Arc::new(RawState {
                next_id: AtomicU64::new(0),
                write,
                pending: Mutex::new(HashMap::new()),
                closed: Mutex::new(None),
                console,
                binding,
            }),
            binding_rx,
        )
    }

    #[test]
    fn binding_calls_are_forwarded() {
        let (state, mut events) = test_state();
        handle_text(
            &state,
            r#"{"method":"Runtime.bindingCalled","params":{"name":"notify","payload":"7"}}"#,
        );
        let event = events.try_recv().expect("binding event");
        assert_eq!(event.name, "notify");
        assert_eq!(event.payload, "7");
        handle_text(
            &state,
            r#"{"method":"Runtime.bindingCalled","params":{"name":"","payload":"8"}}"#,
        );
        assert!(events.try_recv().is_err(), "an unnamed binding is ignored");
    }

    fn test_backend(call_timeout: Duration) -> (Arc<RawCdpBackend>, mpsc::Receiver<Message>) {
        let (write, write_rx) = mpsc::channel(4);
        let (console, _console_rx) = broadcast::channel(1);
        let (binding, _binding_rx) = broadcast::channel(1);
        let state = Arc::new(RawState {
            next_id: AtomicU64::new(0),
            write,
            pending: Mutex::new(HashMap::new()),
            closed: Mutex::new(None),
            console,
            binding,
        });
        (
            Arc::new(RawCdpBackend {
                state,
                call_timeout,
                reader: tokio::spawn(async {}),
                writer: tokio::spawn(async {}),
            }),
            write_rx,
        )
    }

    fn test_key_event() -> KeyEvent {
        KeyEvent {
            kind: KeyEventType::KeyDown,
            key: "ArrowDown".to_string(),
            code: "ArrowDown".to_string(),
            key_code: 40,
            windows_vk: 40,
            native_vk: 40,
            text: None,
        }
    }

    async fn next_frame(frames: &mut mpsc::Receiver<Message>) -> Value {
        let message = frames.recv().await.expect("queued CDP frame");
        let Message::Text(text) = message else {
            panic!("expected a text CDP frame");
        };
        serde_json::from_str(text.as_str()).expect("JSON CDP frame")
    }

    /// Embedded WebViews (Android WebView, INS-R7) may reject the optional
    /// `Log`/`Page` domains while `Runtime` works; connect must keep the
    /// Runtime-backed session instead of failing.
    #[tokio::test]
    async fn connect_tolerates_unsupported_optional_domains() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let addr = listener.local_addr().expect("addr");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut ws = tokio_tungstenite::accept_async(stream)
                .await
                .expect("websocket");
            while let Some(message) = ws.next().await {
                let Ok(Message::Text(text)) = message else {
                    break;
                };
                let request: Value = serde_json::from_str(text.as_str()).expect("request");
                let id = request.get("id").and_then(Value::as_u64).expect("id");
                let method = request
                    .get("method")
                    .and_then(Value::as_str)
                    .expect("method");
                let reply = match method {
                    "Log.enable" | "Page.enable" => json!({
                        "id": id,
                        "error": {"code": -32601, "message": "Method not found"}
                    }),
                    "Runtime.evaluate" => json!({
                        "id": id,
                        "result": {"result": {"type": "object", "value": {"ok": true}}}
                    }),
                    _ => json!({"id": id, "result": {}}),
                };
                ws.send(Message::text(reply.to_string()))
                    .await
                    .expect("reply");
                if method == "Runtime.evaluate" {
                    break;
                }
            }
        });
        let backend = RawCdpBackend::connect(&format!("ws://{addr}/devtools/page/1"))
            .await
            .expect("connect");
        let value = backend.evaluate("({ok:true})").await.expect("evaluate");
        assert_eq!(value.get("ok"), Some(&Value::Bool(true)));
        backend.close().await;
        server.await.expect("server");
    }

    /// A key dispatch with a custom budget must still wait for the device
    /// reply; the longer Tizen budget is an acknowledgement wait, not
    /// fire-and-forget.
    #[tokio::test]
    async fn key_dispatch_with_timeout_waits_for_the_device_reply() {
        let (backend, mut frames) = test_backend(Duration::from_millis(100));
        let event = test_key_event();
        let mut call = tokio::spawn({
            let backend = backend.clone();
            async move {
                backend
                    .dispatch_key_with_timeout(&event, Duration::from_secs(1))
                    .await
            }
        });

        let payload = next_frame(&mut frames).await;
        assert_eq!(payload["method"], "Input.dispatchKeyEvent");
        assert_eq!(payload["params"]["type"], "keyDown");
        let id = payload["id"].as_u64().expect("request id");
        assert!(
            tokio::time::timeout(Duration::from_millis(50), &mut call)
                .await
                .is_err(),
            "the key call must not return before the device reply"
        );

        handle_text(&backend.state, &format!(r#"{{"id":{id},"result":{{}}}}"#));
        call.await
            .expect("key task")
            .expect("reply completes the key call");
        assert!(lock(&backend.state.pending).is_empty());
    }

    /// The explicit budget is enforced, and a reply that arrives after it is
    /// ignored rather than leaking into a later call.
    #[tokio::test]
    async fn key_dispatch_with_timeout_expires_without_a_reply() {
        use impresario_core::command::WireErrorCode;

        let (backend, mut frames) = test_backend(Duration::from_secs(30));
        let event = test_key_event();
        let call = tokio::spawn({
            let backend = backend.clone();
            async move {
                backend
                    .dispatch_key_with_timeout(&event, Duration::from_millis(100))
                    .await
            }
        });

        let payload = next_frame(&mut frames).await;
        let id = payload["id"].as_u64().expect("request id");
        let error = call
            .await
            .expect("key task")
            .expect_err("the reply budget must expire");
        assert_eq!(error.code, WireErrorCode::Timeout);
        assert!(error.message.contains("100 ms"), "{}", error.message);
        assert!(lock(&backend.state.pending).is_empty());

        // A late reply for the expired request is ignored.
        handle_text(&backend.state, &format!(r#"{{"id":{id},"result":{{}}}}"#));
        assert!(lock(&backend.state.pending).is_empty());
    }
}
