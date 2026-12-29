//! `impresario inspector`: the standalone inspector Web UI and its device
//! attachment loop (TASK-INSPECTOR sections 10-14).
//!
//! The process is deliberately independent of `impresario web` and of a
//! resident master. It attaches to one configured device through the existing
//! transport + `Agent` handshake, then polls the additive `Inspector` service.
//! A small HTTP/1.1 server (same hand-written transport as the web console)
//! serves the embedded SPA, JSON endpoints and an SSE stream. MCP tools call
//! the same loopback API.
//!
//! Nothing here changes the run path: the inspector uses its own handshake and
//! only opens the bidirectional `Agent.Session` stream to launch the configured
//! app under test (`AppControl`), keeping it open for the attachment because
//! the agent releases the session when that stream ends.

mod api;
mod assets;
pub(crate) mod convert;
mod flutter;
mod scene;
mod visual;
mod webview;

use std::collections::{BTreeMap, HashMap};
use std::io::Write as _;
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::{Duration, Instant};

use clap::{Args, Subcommand};
use impresario_clients::agent_client::{
    AgentClient, AgentSession, Capability, HandshakeParams, SessionOptions,
};
use impresario_clients::inspector_client::InspectorClient;
use impresario_clients::transport::{
    flutter_bridge_config, flutter_bridge_token, transport_for, DeviceTransport,
    FlutterBridgeConfig,
};
use impresario_core::apps::{self, AppConfig};
use impresario_core::ast::{AppOp, SystemAction};
use impresario_core::command::Command;
use impresario_core::config::{self, DeviceConfig, ImpresarioConfig, InspectorRunConflict};
use impresario_core::home::Home;
use impresario_core::platforms::Platform;
use impresario_core::support::{self, Verb};
use impresario_inspector_core::compact::{compact, CompactOptions};
use impresario_inspector_core::diff::{apply_plan, plan_update, UpdatePlan};
use impresario_inspector_core::prune::{prune_snapshot, PruningOptions};
use impresario_inspector_core::snapshot::{ScreenInfo, ScrollInfo, Snapshot, SnapshotNode};
use impresario_locator::{Rect, Role};
use impresario_proto::v1 as pb;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};
use tokio::sync::{mpsc, oneshot};

use crate::jobs::{lease, JobStore};
use flutter::{BridgeAttempt, FlutterLayerB};
use scene::{AuditEntry, StoredEdit, UndoRecord};
use webview::WebViewManager;

/// Default inspector port (TASK-INSPECTOR section 10.1).
pub const DEFAULT_PORT: u16 = 7311;
/// Default bind address.
pub const DEFAULT_LISTEN: &str = "127.0.0.1";
const MAX_CONNECTIONS: usize = 64;
const IO_TIMEOUT: Duration = Duration::from_secs(30);
const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(20);
/// Detach must never hang behind a wedged agent session or tunnel cleanup.
const DETACH_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);
/// Scene files are small; a quarter-second poll is cheap and keeps the
/// external-edit notice prompt without pulling in another file-watching crate.
const SCENE_WATCH_POLL: Duration = Duration::from_millis(250);
/// Push states for one attachment (INS-R3). Until `Watch` proves that the page
/// pushes changes, the actor keeps polling at `inspector.fps`.
const PUSH_PROBING: u8 = 0;
const PUSH_ACTIVE: u8 = 1;
const PUSH_FALLBACK: u8 = 2;
/// Long-poll budget for one `Inspector.Watch` call.
const WATCH_TIMEOUT_MS: u32 = 5_000;
/// The SPA needs CSSOM positioning for its virtualized tree and overlay.
const INSPECTOR_CSP: &str = "default-src 'none'; script-src 'self'; \
     style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
     connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// `impresario inspector [status]`.
#[derive(Debug, Args)]
pub struct InspectorArgs {
    #[command(subcommand)]
    pub command: Option<InspectorCommand>,
    /// Device name to attach at startup (default: the first configured device).
    #[arg(long, value_name = "NAME")]
    pub device: Option<String>,
    /// Optional app name from impresario.apps.config to launch/attach. Without
    /// it the inspector attaches device-first; apps can be switched at runtime.
    #[arg(long, value_name = "NAME")]
    pub app: Option<String>,
    /// Port to listen on (0 = any free port, printed on start).
    #[arg(long, value_name = "PORT")]
    pub port: Option<u16>,
    /// Bind address (loopback by default).
    #[arg(long, value_name = "ADDR")]
    pub listen: Option<String>,
    /// Bearer token; required for a non-loopback bind.
    #[arg(long, value_name = "TOKEN")]
    pub token: Option<String>,
    /// Open the UI in the default browser after binding.
    #[arg(long)]
    pub open: bool,
}

/// Inspector subcommands.
#[derive(Debug, Subcommand)]
pub enum InspectorCommand {
    /// Show the running inspector's URL, device and revision.
    Status {
        /// Machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Run the hardware-free core pipeline benchmark (mock snapshots).
    ///
    /// Measures pruning, diffing, delta application, compact rendering and
    /// JSON serialization for the requested scenario. Real-device timings
    /// remain a manual run; this command makes the mock path reproducible in
    /// CI and records payload sizes.
    Bench {
        /// Number of samples.
        #[arg(long, default_value_t = 200)]
        samples: usize,
        /// Number of synthetic nodes before pruning.
        #[arg(long, default_value_t = 1200)]
        nodes: usize,
        /// Scenario: scroll, navigate or modal.
        #[arg(long, default_value = "scroll")]
        scenario: String,
        /// Device name label for the report (no device is attached).
        #[arg(long, value_name = "NAME")]
        device: Option<String>,
        /// Machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
}

/// One structured HTTP/MCP error.
#[derive(Debug)]
pub(crate) struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
    pub details: Option<Value>,
}

impl ApiError {
    pub(crate) fn new(
        status: u16,
        code: impl Into<String>,
        message: impl Into<String>,
        details: Option<Value>,
    ) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
            details,
        }
    }

    pub(crate) fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, "BAD_REQUEST", message, None)
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self::new(404, "NOT_FOUND", message, None)
    }

    pub(crate) fn internal(message: impl Into<String>) -> Self {
        Self::new(500, "INTERNAL", message, None)
    }

    pub(crate) fn unauthorized() -> Self {
        Self::new(
            401,
            "UNAUTHORIZED",
            "a bearer token is required for this inspector",
            None,
        )
    }

    pub(crate) fn to_value(&self) -> Value {
        json!({
            "ok": false,
            "error": {
                "code": self.code,
                "message": self.message,
                "details": self.details,
            }
        })
    }
}

/// Lease state surfaced to the Web UI and `/healthz` (INS-R2).
#[derive(Debug, Clone, Serialize)]
pub struct LeaseStatus {
    /// `interactive` while the inspector may send input, `readonly` while a
    /// run owns the device.
    pub mode: String,
    /// The preempting run's job id, when known.
    pub owner: Option<String>,
}

/// Live attachment metadata returned by `/api/status`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttachmentStatus {
    pub attached: bool,
    pub device: Option<String>,
    pub platform: Option<String>,
    pub session_id: Option<String>,
    pub rev: u64,
    pub settled: bool,
    pub acquisition_ms: u64,
    pub nodes: usize,
    pub truncated: bool,
    pub error: Option<String>,
    pub frozen: bool,
    pub lease: Option<LeaseStatus>,
    /// Acquisition path of the last snapshot: `"a"` for the platform
    /// accessibility tree or `"b"` for the opt-in Flutter bridge (INS-6.2).
    pub layer: Option<String>,
    /// Flutter Layer B bridge endpoint (`host:port`) resolved for this
    /// attachment, when one is configured or forwarded (INS-6.2). `None`
    /// means Layer A only.
    pub bridge_endpoint: Option<String>,
    /// App name the inspector last opened/activated (device-first sessions
    /// start with no app).
    pub app: Option<String>,
    /// System panels the attached platform can open, from the support matrix
    /// (`impresario_core::support`): the SPA never reimplements the matrix.
    pub system_actions: Vec<String>,
}

/// System panels a platform can honestly open (single source: the planner's
/// support matrix). The SPA renders exactly these.
fn system_actions_for(platform: Platform) -> Vec<String> {
    let mut actions = Vec::new();
    if support::action_support(platform, Verb::SystemNotifications).is_supported() {
        actions.push("notifications".to_string());
    }
    if support::action_support(platform, Verb::SystemSettings).is_supported() {
        actions.push("settings".to_string());
    }
    actions
}

/// Decide the master-owned revision for a new capture.
///
/// `None` means the capture renders identically to the last published content
/// and must not wake SSE subscribers. Otherwise the revision is strictly
/// greater than `last_rev` and never zero, so it stays monotonic across
/// executor reconnects and reattach.
fn next_publish_rev(
    previous: Option<&Snapshot>,
    last_rev: u64,
    status_rev: u64,
    candidate: &Snapshot,
) -> Option<u64> {
    if let Some(prev) = previous {
        // The status revision is the one the master last showed the UI; when it
        // still matches the published revision (no detach/reattach reset), an
        // identical capture changes nothing. The snapshot's own wire rev is
        // irrelevant here: the executor may increment it on every poll.
        if status_rev == last_rev && prev.same_content(candidate) {
            return None;
        }
    }
    Some(last_rev.saturating_add(1).max(1))
}

/// One external scene-file change detected by the watcher.
struct SceneChange {
    path: PathBuf,
    previous_revision: Option<String>,
    revision: Option<String>,
}

/// Watched scene files and their last known SHA-256 revision. The inspector
/// updates the baseline after its own writes; any different digest observed by
/// [`Self::scan`] is an external edit (TASK-INSPECTOR 9.3).
#[derive(Default)]
pub(crate) struct SceneWatch {
    entries: Mutex<HashMap<PathBuf, Option<String>>>,
}

/// Held across an inspector scene write so the scanner cannot sample the file
/// between the old and new revisions and report the inspector's own write as
/// an external edit.
pub(crate) struct SceneWriteGuard<'a> {
    entries: std::sync::MutexGuard<'a, HashMap<PathBuf, Option<String>>>,
}

impl SceneWriteGuard<'_> {
    /// Record the revision the write left on disk.
    pub(crate) fn record(&mut self, path: &Path, revision: Option<&str>) {
        self.entries
            .insert(path.to_path_buf(), revision.map(str::to_string));
    }
}

impl SceneWatch {
    /// Register a scene (or refresh the baseline after an inspector write).
    fn note(&self, path: &Path, revision: Option<&str>) {
        self.begin_write().record(path, revision);
    }

    /// Lock the baseline table for the duration of an inspector write.
    pub(crate) fn begin_write(&self) -> SceneWriteGuard<'_> {
        SceneWriteGuard {
            entries: self
                .entries
                .lock()
                .unwrap_or_else(|poison| poison.into_inner()),
        }
    }

    /// Compare every watched file with its baseline and advance the baselines.
    ///
    /// A baseline changed while the file was being read (an inspector commit)
    /// wins, so the inspector never reports its own write as an external edit.
    fn scan(&self) -> Vec<SceneChange> {
        let watched: Vec<(PathBuf, Option<String>)> = {
            let entries = self
                .entries
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            entries
                .iter()
                .map(|(path, revision)| (path.clone(), revision.clone()))
                .collect()
        };
        let mut changes = Vec::new();
        for (path, previous) in watched {
            let current = file_revision(&path);
            let mut entries = self
                .entries
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let Some(baseline) = entries.get_mut(&path) else {
                continue;
            };
            if *baseline != previous || previous == current {
                continue;
            }
            *baseline = current.clone();
            drop(entries);
            changes.push(SceneChange {
                path,
                previous_revision: previous,
                revision: current,
            });
        }
        changes
    }
}

/// SHA-256 of a scene file, or `None` when it is missing or unreadable.
fn file_revision(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(revision_of_bytes(&bytes))
}

fn revision_of_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    // digest 0.11 no longer formats its output with `{:x}`.
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut revision, byte| {
            // Writing to a `String` cannot fail.
            let _ = write!(revision, "{byte:02x}");
            revision
        })
}

/// Shared state for the HTTP threads and the device actor.
pub(crate) struct Shared {
    pub home: Home,
    pub base: PathBuf,
    pub config: ImpresarioConfig,
    pub devices: Vec<DeviceConfig>,
    pub apps: Vec<AppConfig>,
    pub app_name: Option<String>,
    pub token: Option<String>,
    pub bind: String,
    pub port: u16,
    pub loopback: bool,
    pub url: String,
    pub started_at: String,
    pub started: Instant,
    pub latest: RwLock<Option<Arc<Snapshot>>>,
    pub status: RwLock<AttachmentStatus>,
    pub subscribers: Mutex<Vec<std::sync::mpsc::Sender<String>>>,
    pub changed: Mutex<u64>,
    pub changed_cv: Condvar,
    pub commands: mpsc::UnboundedSender<DeviceCommand>,
    pub handle: tokio::runtime::Handle,
    pub edits: Mutex<std::collections::HashMap<String, StoredEdit>>,
    pub undo: Mutex<std::collections::HashMap<PathBuf, UndoRecord>>,
    pub audit: Mutex<Vec<AuditEntry>>,
    pub scene_watch: SceneWatch,
    /// Serializes actor polls with push-driven polls so revisions cannot be
    /// published out of acquisition order.
    pub snapshot_gate: tokio::sync::Mutex<()>,
    pub frozen: AtomicBool,
    /// Last master-owned revision. It survives detach/reattach and only
    /// advances when the published content actually changes.
    pub published_rev: AtomicU64,
    pub connections: AtomicUsize,
}

impl Shared {
    #[allow(clippy::too_many_arguments)]
    fn new(
        home: Home,
        base: PathBuf,
        config: ImpresarioConfig,
        devices: Vec<DeviceConfig>,
        apps: Vec<AppConfig>,
        app_name: Option<String>,
        token: Option<String>,
        bind: String,
        port: u16,
        loopback: bool,
        url: String,
        commands: mpsc::UnboundedSender<DeviceCommand>,
        handle: tokio::runtime::Handle,
    ) -> Self {
        Self {
            home,
            base,
            config,
            devices,
            apps,
            app_name,
            token,
            bind,
            port,
            loopback,
            url,
            started_at: crate::time_fmt::rfc3339_utc(crate::time_fmt::now_millis()),
            started: Instant::now(),
            latest: RwLock::new(None),
            status: RwLock::new(AttachmentStatus::default()),
            subscribers: Mutex::new(Vec::new()),
            changed: Mutex::new(0),
            changed_cv: Condvar::new(),
            commands,
            handle,
            edits: Mutex::new(std::collections::HashMap::new()),
            undo: Mutex::new(std::collections::HashMap::new()),
            audit: Mutex::new(Vec::new()),
            scene_watch: SceneWatch::default(),
            snapshot_gate: tokio::sync::Mutex::new(()),
            frozen: AtomicBool::new(false),
            published_rev: AtomicU64::new(0),
            connections: AtomicUsize::new(0),
        }
    }

    /// The latest snapshot, if one was acquired.
    pub(crate) fn latest_snapshot(&self) -> Option<Arc<Snapshot>> {
        self.latest
            .read()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    /// Register a scene file and its current revision with the watcher.
    pub(crate) fn watch_scene(&self, path: &Path, revision: Option<&str>) {
        self.scene_watch.note(path, revision);
    }

    /// Poll watched scene files and fan external edits out as SSE updates.
    ///
    /// Scene events ride the existing `update` event with `kind: "scene"` so
    /// the SPA needs no second connection and the snapshot revision (and its
    /// `/api/wait` semantics) is untouched.
    fn poll_scene_watch(&self) {
        for change in self.scene_watch.scan() {
            let display = change
                .path
                .strip_prefix(&self.base)
                .unwrap_or(&change.path)
                .to_string_lossy()
                .replace('\\', "/");
            let event = json!({
                "kind": "scene",
                "event": "changed",
                "path": display,
                "revision": change.revision,
                "previous_revision": change.previous_revision,
                "origin": "disk",
                "at": crate::time_fmt::rfc3339_utc(crate::time_fmt::now_millis()),
            })
            .to_string();
            let mut subscribers = self
                .subscribers
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            subscribers.retain(|sender| sender.send(event.clone()).is_ok());
        }
    }

    /// Current attachment status with the frozen flag applied.
    pub(crate) fn status(&self) -> AttachmentStatus {
        let mut status = self
            .status
            .read()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        status.frozen = self.frozen.load(Ordering::Relaxed);
        status
    }

    /// The app name the inspector is currently working with: the attached
    /// runtime selection when there is one, else the `--app` default while
    /// nothing is attached. An attached device that cleared its app reports
    /// no app even when `--app` was configured.
    pub(crate) fn current_app(&self) -> Option<String> {
        let status = self.status();
        if status.attached {
            status.app
        } else {
            status.app.or_else(|| self.app_name.clone())
        }
    }

    /// Bundle/package ids of every configured app that supports `platform`.
    /// The Apple executor uses them to follow an app opened by navigation
    /// when the session targets SpringBoard/PineBoard (I-230).
    pub(crate) fn app_ids_for(&self, platform: Platform) -> Vec<String> {
        let mut ids: Vec<String> = self
            .apps
            .iter()
            .filter_map(|app| app.platform_id(platform))
            .map(str::to_string)
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }

    /// Register one SSE subscriber.
    pub(crate) fn subscribe(&self) -> std::sync::mpsc::Receiver<String> {
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut subscribers = self
            .subscribers
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        subscribers.push(sender);
        receiver
    }

    /// Block until the revision advances past `since`, or the timeout elapses.
    pub(crate) fn wait_for_rev(&self, since: u64, timeout: Duration) -> u64 {
        let mut rev = self
            .changed
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if *rev <= since {
            let (next, _) = self
                .changed_cv
                .wait_timeout_while(rev, timeout, |current| *current <= since)
                .unwrap_or_else(|poison| poison.into_inner());
            rev = next;
        }
        *rev
    }

    /// Publish a snapshot: choose a full/delta update, store it and fan out.
    ///
    /// The executor owns its own wire revision and may increment it on every
    /// poll. The master owns the published revision: it only advances when the
    /// normalized content changes, so a static screen keeps one revision and
    /// idle SSE clients see no traffic (TASK-INSPECTOR 6.5).
    pub(crate) fn publish(&self, mut snapshot: Snapshot) {
        let previous = self.latest_snapshot();
        let last_rev = self.published_rev.load(Ordering::Acquire);
        let current = self.status();
        let Some(rev) = next_publish_rev(previous.as_deref(), last_rev, current.rev, &snapshot)
        else {
            // Identical content: refresh the counters shown in the footer
            // without advancing the revision or waking subscribers.
            if let Some(prev) = previous.as_deref() {
                self.refresh_status(prev, &snapshot);
            }
            return;
        };
        snapshot.rev = rev;
        self.published_rev.store(rev, Ordering::Release);
        let plan = match previous.as_deref() {
            Some(prev) if prev.rev != snapshot.rev => plan_update(prev, &snapshot),
            _ => UpdatePlan::Full(snapshot.clone()),
        };
        let status = self.status_with_snapshot(&snapshot);
        let screen = snapshot.screen.clone();
        let degraded = snapshot.degraded.clone();
        let settled = snapshot.settled;
        let event = match &plan {
            UpdatePlan::Full(full) => json!({
                "kind": "full",
                "snapshot": full,
                "status": status,
            }),
            UpdatePlan::Delta(delta) => json!({
                "kind": "delta",
                "delta": delta,
                // A delta only carries nodes; screen rotation, degraded
                // reasons and settled state still need to reach the client.
                "screen": screen,
                "degraded": degraded,
                "settled": settled,
                "status": status,
            }),
        };
        let text = event.to_string();
        {
            let mut latest = self
                .latest
                .write()
                .unwrap_or_else(|poison| poison.into_inner());
            *latest = Some(Arc::new(snapshot.clone()));
        }
        {
            let mut current = self
                .status
                .write()
                .unwrap_or_else(|poison| poison.into_inner());
            *current = status;
        }
        {
            let mut subscribers = self
                .subscribers
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            subscribers.retain(|sender| sender.send(text.clone()).is_ok());
        }
        {
            let mut rev = self
                .changed
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            *rev = snapshot.rev;
        }
        self.changed_cv.notify_all();
    }

    /// Refresh per-poll counters without publishing a revision.
    fn refresh_status(&self, previous: &Snapshot, next: &Snapshot) {
        let mut status = self
            .status
            .write()
            .unwrap_or_else(|poison| poison.into_inner());
        status.rev = previous.rev;
        status.settled = next.settled;
        status.acquisition_ms = next.stats.acquisition_ms;
        status.nodes = next.nodes.len();
        status.truncated = next.degraded.iter().any(|entry| entry.partial);
        status.error = None;
    }

    fn status_with_snapshot(&self, snapshot: &Snapshot) -> AttachmentStatus {
        let mut status = self.status();
        status.rev = snapshot.rev;
        status.settled = snapshot.settled;
        status.acquisition_ms = snapshot.stats.acquisition_ms;
        status.nodes = snapshot.nodes.len();
        status.truncated = snapshot.degraded.iter().any(|entry| entry.partial);
        status.error = None;
        status
    }

    /// Replace the attachment status and wake SSE clients.
    pub(crate) fn set_status(&self, status: AttachmentStatus) {
        let rev = status.rev;
        {
            let mut current = self
                .status
                .write()
                .unwrap_or_else(|poison| poison.into_inner());
            *current = status.clone();
        }
        {
            let mut current = self
                .changed
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            *current = rev;
        }
        {
            let event = json!({ "kind": "status", "status": status }).to_string();
            let mut subscribers = self
                .subscribers
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            subscribers.retain(|sender| sender.send(event.clone()).is_ok());
        }
        self.changed_cv.notify_all();
    }

    /// Send a command to the device actor and block for its reply.
    pub(crate) fn command<T>(
        &self,
        build: impl FnOnce(oneshot::Sender<Result<T, String>>) -> DeviceCommand,
    ) -> Result<T, String> {
        let (sender, receiver) = oneshot::channel();
        self.commands
            .send(build(sender))
            .map_err(|_| "the inspector device loop is not running".to_string())?;
        self.handle
            .block_on(receiver)
            .map_err(|_| "the inspector device loop dropped the request".to_string())?
    }
}

/// Commands handled by the device actor.
pub(crate) enum DeviceCommand {
    Attach {
        name: String,
        /// Optional app to open as part of the attach (Apple app switching
        /// and the device-first UI's "attach with app" path).
        app: Option<String>,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Detach {
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// Device-first app switching (runtime): launch/activate/terminate a
    /// configured app through the shared agent session, or clear the
    /// selection with `None`.
    SetApp {
        app: Option<String>,
        op: AppOp,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// Open an OS panel (notifications/settings) on the attached device.
    System {
        action: SystemAction,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Input {
        request: pb::InspectorInputRequest,
        reply: oneshot::Sender<Result<pb::InspectorInputResponse, String>>,
    },
    Screenshot {
        reply: oneshot::Sender<Result<pb::InspectorSnapshotResponse, String>>,
    },
    Stop,
}

/// Acquisition shared by the actor and the push watcher: one request shape,
/// one publish path, serialized by [`Shared::snapshot_gate`].
#[derive(Clone)]
struct Snapshotter {
    shared: Arc<Shared>,
    inspector: InspectorClient,
    session_id: String,
    device: DeviceConfig,
    /// Opt-in Flutter Layer B bridge. When absent, every acquisition uses the
    /// agent's platform accessibility tree (Layer A).
    bridge: Option<FlutterLayerB>,
    /// INS-R7: native WebView DOM bridge shared with the input path.
    webview: Arc<tokio::sync::Mutex<WebViewManager>>,
    /// Cleared when the attachment detaches, so an acquisition already in
    /// flight cannot publish another device's screen afterwards.
    alive: Arc<AtomicBool>,
}

impl Snapshotter {
    async fn poll(&self, include_screenshot: bool) -> Result<(), String> {
        let _gate = self.shared.snapshot_gate.lock().await;
        if !self.alive.load(Ordering::Relaxed) {
            return Ok(());
        }
        let request = pb::InspectorSnapshotRequest {
            include_system_ui: self.shared.config.inspector.include_system_ui,
            min_visible_fraction: self.shared.config.inspector.min_visible_fraction(),
            max_nodes: 0,
            max_depth: 0,
            // The Web UI decides per request whether it wants `raw`
            // (`?include_raw=1`); the polled snapshot must carry it or the
            // flag can never be honoured. `snapshot_json` strips it again for
            // ordinary requests.
            include_raw: true,
            include_screenshot,
            screenshot_only: false,
            screenshot_scale: u32::from(self.shared.config.inspector.screenshot_scale),
            // Flutter Layer B opts in to widget metadata for the details pane
            // (INS-6.3). Layer A agents ignore the field, and the package only
            // walks the widget tree when it is set.
            include_widgets: true,
            // The Apple executor follows an app opened by navigation when the
            // session targets the OS surface (I-230). Other executors ignore
            // the field (they always snapshot the foreground window).
            app_ids: self.shared.app_ids_for(self.device.platform),
        };
        // Layer B first (INS-6.2). The bridge is tree-only, so a screenshot
        // request must go to the agent; a failed attempt falls through to
        // Layer A without failing the poll.
        if !include_screenshot {
            if let Some(bridge) = &self.bridge {
                match bridge.snapshot(&request, &self.device).await {
                    BridgeAttempt::Snapshot(response) => {
                        if !self.alive.load(Ordering::Relaxed) {
                            return Ok(());
                        }
                        // Layer B is the Flutter semantics tree; any previously
                        // bridged native WebView session no longer matches it.
                        self.webview.lock().await.clear().await;
                        let snapshot = convert::snapshot_from_proto(&response, &self.device);
                        self.set_layer("b");
                        self.shared.publish(snapshot);
                        return Ok(());
                    }
                    BridgeAttempt::Skip => {}
                    BridgeAttempt::Failed(error) => {
                        tracing::debug!(
                            %error,
                            device = %self.device.name,
                            "Flutter Layer B snapshot failed; using Layer A"
                        );
                    }
                }
            }
        }
        let response = tokio::time::timeout(
            SNAPSHOT_TIMEOUT,
            self.inspector.snapshot(&self.session_id, request),
        )
        .await
        .map_err(|_| "snapshot acquisition timed out".to_string())?
        .map_err(|error| error.to_string())?;
        if !self.alive.load(Ordering::Relaxed) {
            return Ok(());
        }
        let mut snapshot = convert::snapshot_from_proto(&response, &self.device);
        // INS-R7: merge debuggable native WebView DOM under its native node;
        // unavailable bridges degrade while keeping the accessibility subtree.
        self.webview
            .lock()
            .await
            .augment(&mut snapshot, &self.device)
            .await;
        if !self.alive.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.set_layer("a");
        self.shared.publish(snapshot);
        Ok(())
    }

    /// Record which acquisition path produced the latest snapshot. Only a
    /// change wakes status subscribers.
    fn set_layer(&self, layer: &str) {
        let mut status = self.shared.status();
        if status.layer.as_deref() == Some(layer) {
            return;
        }
        status.layer = Some(layer.to_string());
        self.shared.set_status(status);
    }
}

/// Aborts the push watcher when the attachment detaches.
struct WatchTask {
    handle: tokio::task::JoinHandle<()>,
    alive: Arc<AtomicBool>,
}

impl Drop for WatchTask {
    fn drop(&mut self) {
        self.alive.store(false, Ordering::Relaxed);
        self.handle.abort();
    }
}

/// Long-poll the executor for page changes and acquire a snapshot at most once
/// per `inspector.fps` interval (INS-R3).
///
/// A `Watch` reply with `push = false`, an `UNIMPLEMENTED` error (old executor)
/// or a transport failure permanently switches this attachment to the fps
/// polling fallback; the actor ticker then resumes acquisition.
fn spawn_watch(
    shared: Arc<Shared>,
    inspector: InspectorClient,
    session_id: String,
    device: DeviceConfig,
    bridge: Option<FlutterLayerB>,
    webview: Arc<tokio::sync::Mutex<WebViewManager>>,
    push: Arc<AtomicU8>,
) -> WatchTask {
    let interval = shared.config.inspector.poll_interval();
    let alive = Arc::new(AtomicBool::new(true));
    let snapshotter = Snapshotter {
        shared,
        inspector,
        session_id,
        device,
        bridge,
        webview,
        alive: Arc::clone(&alive),
    };
    let handle = tokio::spawn(async move {
        let mut after = 0_u64;
        let watch_budget =
            Duration::from_millis(u64::from(WATCH_TIMEOUT_MS)) + Duration::from_secs(5);
        let mut last = Instant::now();
        loop {
            let request = pb::InspectorWatchRequest {
                after_seq: after,
                timeout_ms: WATCH_TIMEOUT_MS,
            };
            let response = match tokio::time::timeout(
                watch_budget,
                snapshotter
                    .inspector
                    .watch(&snapshotter.session_id, request),
            )
            .await
            {
                Ok(Ok(response)) => response,
                Ok(Err(error)) => {
                    tracing::debug!(%error, "inspector push unavailable; polling instead");
                    push.store(PUSH_FALLBACK, Ordering::Relaxed);
                    return;
                }
                Err(_) => {
                    tracing::debug!("inspector watch timed out; polling instead");
                    push.store(PUSH_FALLBACK, Ordering::Relaxed);
                    return;
                }
            };
            if !response.push {
                push.store(PUSH_FALLBACK, Ordering::Relaxed);
                return;
            }
            push.store(PUSH_ACTIVE, Ordering::Relaxed);
            after = response.seq;
            // Changes arrive as fast as the DOM mutates; the snapshot rate is
            // still capped at `inspector.fps`. A long-poll that timed out has
            // usually already covered the interval, so this is a no-op and the
            // acquisition below doubles as the idle heartbeat.
            tokio::time::sleep(interval.saturating_sub(last.elapsed())).await;
            if let Err(error) = snapshotter.poll(false).await {
                tracing::debug!(%error, "push snapshot acquisition failed");
            }
            last = Instant::now();
        }
    });
    WatchTask { handle, alive }
}

/// What a live run lease means for the inspector (INS-R2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunConflictAction {
    /// No run: the inspector keeps (or restores) interactive input.
    Keep,
    /// A run owns the device; inspection continues without input.
    Readonly,
    /// `exclusive`: give the device to the run and detach the inspector.
    Detach,
}

fn run_conflict_action(conflict: InspectorRunConflict, run_job: Option<&str>) -> RunConflictAction {
    match (run_job, conflict) {
        (None, _) => RunConflictAction::Keep,
        (Some(_), InspectorRunConflict::Exclusive) => RunConflictAction::Detach,
        // Runs are refused under block_run, so this only covers a lease that
        // appeared from an older process; keep inspection safe without input.
        (Some(_), InspectorRunConflict::Readonly | InspectorRunConflict::BlockRun) => {
            RunConflictAction::Readonly
        }
    }
}

/// A logical point that must be tapped before the real Layer B input.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LayerBTapPoint {
    x: f32,
    y: f32,
}

/// Translate a Layer B node ref into a native-agent coordinate input.
///
/// The bridge is read-only, so the Android agent never sees Layer B node ids
/// in its own `inspectorNodes` map. A tap by ref must therefore become the
/// node's logical center before it reaches the agent; otherwise the agent
/// falls back to `(0, 0)`. Type-by-ref returns a focus tap for the caller to
/// send first, then the request itself targets the focused field.
fn prepare_layer_b_input(
    request: &mut pb::InspectorInputRequest,
    layer: Option<&str>,
    snapshot: Option<&Snapshot>,
) -> Result<Option<LayerBTapPoint>, String> {
    if layer != Some("b") || request.node_id == 0 {
        return Ok(None);
    }
    let kind = pb::InspectorInputKind::try_from(request.kind)
        .map_err(|_| format!("unknown inspector input kind {}", request.kind))?;
    if !matches!(
        kind,
        pb::InspectorInputKind::Tap | pb::InspectorInputKind::Type
    ) {
        return Ok(None);
    }
    let snapshot = snapshot.ok_or_else(|| {
        "the Flutter Layer B snapshot is unavailable; wait for a refresh".to_string()
    })?;
    let node = snapshot.find(request.node_id).ok_or_else(|| {
        format!(
            "Layer B node {} is not in the latest snapshot",
            request.node_id
        )
    })?;
    let (x, y) = node.bounds.center();
    request.node_id = 0;
    if kind == pb::InspectorInputKind::Type {
        return Ok(Some(LayerBTapPoint { x, y }));
    }
    request.x = x;
    request.y = y;
    Ok(None)
}

struct Attachment {
    device: DeviceConfig,
    transport: Box<dyn DeviceTransport>,
    agent: AgentClient,
    session_id: String,
    /// Handshake capabilities of this executor (copied: the handshake value
    /// itself is not stored on the attachment).
    capabilities: Vec<Capability>,
    /// The `Agent.Session` stream used for `AppControl`. Opened at connect
    /// when an app was requested, or lazily on the first runtime switch. It
    /// must stay open for the whole attachment: the Apple agent releases the
    /// handshake session as soon as the stream ends, which would invalidate
    /// the `Inspector` RPCs that share its session id.
    app_session: Option<AgentSession>,
    /// App name last opened/activated through this attachment.
    current_app: Option<String>,
    inspector: InspectorClient,
    /// Opt-in Flutter Layer B bridge endpoint for this attachment.
    bridge: Option<FlutterLayerB>,
    /// INS-R7: native WebView DOM bridge sessions and transport forwards.
    webview: Arc<tokio::sync::Mutex<WebViewManager>>,
    push: Arc<AtomicU8>,
    _watch: WatchTask,
    /// INS-R2 interactive lease. Dropping it (detach/shutdown) releases the
    /// device without touching a preempting run's lease.
    lease: lease::InspectorGuard,
}

impl Attachment {
    fn has(&self, capability: Capability) -> bool {
        self.capabilities.contains(&capability)
    }

    /// Open the shared `Agent.Session` stream on first use.
    async fn control_session(&mut self) -> Result<&AgentSession, String> {
        if self.app_session.is_none() {
            let session = self
                .agent
                .open_session(&self.session_id, SessionOptions::default())
                .await
                .map_err(|error| format!("cannot open the agent session: {error}"))?;
            self.app_session = Some(session);
        }
        self.app_session
            .as_ref()
            .ok_or_else(|| "the agent session is unavailable".to_string())
    }
}

/// The actor ticker must acquire unless in-page push is proven active.
///
/// `PUSH_PROBING` still polls so a slow or old executor keeps refreshing while
/// the first `Watch` call is in flight; `PUSH_FALLBACK` restores polling for
/// the rest of the attachment.
fn poll_on_tick(push: u8) -> bool {
    push != PUSH_ACTIVE
}

struct Actor {
    shared: Arc<Shared>,
    attachment: Option<Attachment>,
}

impl Actor {
    async fn attach(&mut self, name: &str, app_name: Option<String>) -> Result<(), String> {
        if self
            .attachment
            .as_ref()
            .is_some_and(|attachment| attachment.device.name == name)
        {
            if app_name.is_none() {
                return Ok(());
            }
            self.detach().await;
        }
        let device = self
            .shared
            .devices
            .iter()
            .find(|device| device.name == name)
            .cloned()
            .ok_or_else(|| format!("unknown device '{name}'"))?;
        let selected = app_name.or_else(|| self.shared.app_name.clone());
        let app = match selected.as_ref() {
            Some(name) => Some(
                self.shared
                    .apps
                    .iter()
                    .find(|app| &app.name == name)
                    .ok_or_else(|| format!("unknown app '{name}'"))?,
            ),
            None => None,
        };
        // INS-R2: a run already on the device wins according to the configured
        // policy before the inspector opens a transport of its own.
        let store = JobStore::new(&self.shared.home);
        if let Some(run) = lease::run_owner(&store, name) {
            match self.shared.config.inspector.run_conflict {
                InspectorRunConflict::Readonly => {}
                InspectorRunConflict::Exclusive => {
                    return Err(format!(
                        "run '{}' currently owns device '{name}' \
                         (inspector.run_conflict=exclusive)",
                        run.job
                    ));
                }
                InspectorRunConflict::BlockRun => {
                    return Err(format!(
                        "run '{}' currently owns device '{name}' \
                         (inspector.run_conflict=block_run)",
                        run.job
                    ));
                }
            }
        }
        let guard =
            lease::acquire_inspector(&store, name, self.shared.config.inspector.run_conflict)?;
        let attachment = connect(Arc::clone(&self.shared), device, app, guard).await?;
        let current_run = lease::run_owner(&store, name).map(|run| run.job);
        if current_run.is_some() {
            // A run started while the transport connected: the inspector lease
            // file must agree with the read-only status below.
            attachment.lease.set_mode(lease::LeaseMode::Readonly)?;
        }
        let lease = current_run.as_ref().map_or(
            LeaseStatus {
                mode: "interactive".to_string(),
                owner: None,
            },
            |job| LeaseStatus {
                mode: "readonly".to_string(),
                owner: Some(job.clone()),
            },
        );
        self.shared.set_status(AttachmentStatus {
            attached: true,
            device: Some(attachment.device.name.clone()),
            platform: Some(attachment.device.platform.as_str().to_string()),
            session_id: Some(attachment.session_id.clone()),
            lease: Some(lease),
            bridge_endpoint: attachment
                .bridge
                .as_ref()
                .map(|bridge| bridge.endpoint().to_string()),
            app: attachment.current_app.clone(),
            system_actions: system_actions_for(attachment.device.platform),
            ..AttachmentStatus::default()
        });
        self.attachment = Some(attachment);
        // A run may have started while the transport connected.
        if let Err(error) = self.sync_lease().await {
            tracing::debug!(%error, "inspector lease sync failed after attach");
        }
        if self.attachment.is_none() {
            return Err(self
                .shared
                .status()
                .error
                .unwrap_or_else(|| "the device was taken by a run during attach".to_string()));
        }
        if let Err(error) = self.poll(false).await {
            if self.attachment.is_none() {
                // The initial snapshot timed out (or the runner died): the
                // poll already detached the broken session, so report attach
                // failure with the clear error on status instead of leaving
                // a half-attached inspector (#153/#154).
                return Err(error);
            }
            let mut status = self.shared.status();
            status.error = Some(error);
            self.shared.set_status(status);
        }
        Ok(())
    }

    async fn detach(&mut self) {
        let Some(attachment) = self.attachment.take() else {
            return;
        };
        let Attachment {
            mut transport,
            agent,
            session_id,
            app_session,
            webview,
            _watch: watch,
            ..
        } = attachment;
        // Stop the push watcher before the session is torn down; an
        // acquisition already in flight will see the cleared `alive` flag and
        // will not publish after `latest` is reset below.
        drop(watch);
        // INS-R7: close WebView DevTools sessions and abort their forwards
        // before the transport tears down.
        if tokio::time::timeout(DETACH_SHUTDOWN_TIMEOUT, async {
            webview.lock().await.shutdown().await;
        })
        .await
        .is_err()
        {
            tracing::warn!("timed out closing WebView bridge sessions during detach");
        }
        let shutdown = async {
            if let Some(session) = app_session.as_ref() {
                let _ = session.shutdown(false).await;
            } else {
                let _ = agent.shutdown_session(&session_id, false).await;
            }
        };
        if tokio::time::timeout(DETACH_SHUTDOWN_TIMEOUT, shutdown)
            .await
            .is_err()
        {
            tracing::warn!("timed out stopping the agent session during detach");
        }
        if tokio::time::timeout(DETACH_SHUTDOWN_TIMEOUT, transport.teardown())
            .await
            .is_err()
        {
            tracing::warn!("timed out tearing down the device transport during detach");
        }
        // A detached inspector has no current screen: the next attach must
        // start from a full snapshot, and /api/snapshot must not serve the
        // previous device's tree. The published revision itself stays
        // monotonic across reattach.
        *self
            .shared
            .latest
            .write()
            .unwrap_or_else(|poison| poison.into_inner()) = None;
        self.shared.set_status(AttachmentStatus {
            attached: false,
            error: None,
            ..AttachmentStatus::default()
        });
    }

    /// Device-first app switching: launch, activate, background or terminate a
    /// configured app through the shared `Agent.Session`. `None` clears the
    /// selection in the UI; a named `background` is the tracked route back to
    /// the OS surface.
    ///
    /// Android switches in-session; `web` navigates to the app URL; Apple
    /// retargets XCUITest to the named bundle (or to SpringBoard/PineBoard for
    /// `background`, I-228). The native TV transports own the app process, so a
    /// *different* app there still requires a re-attach; the API refuses
    /// honestly and the SPA re-attaches.
    async fn set_app(&mut self, name: Option<String>, op: AppOp) -> Result<(), String> {
        self.ensure_interactive("app control").await?;
        let Some(attachment) = self.attachment.as_mut() else {
            return Err("no device is attached".to_string());
        };
        let Some(name) = name else {
            attachment.current_app = None;
            let mut status = self.shared.status();
            status.app = None;
            self.shared.set_status(status);
            return Ok(());
        };
        let platform = attachment.device.platform;
        if matches!(op, AppOp::Background)
            && matches!(platform, Platform::Web | Platform::WebOs | Platform::Tizen)
        {
            return Err(format!(
                "NOT_SUPPORTED: app background is not supported on '{platform}'"
            ));
        }
        let switching = attachment.current_app.as_deref() != Some(name.as_str());
        let needs_attach = matches!(platform, Platform::WebOs | Platform::Tizen);
        if switching && needs_attach {
            return Err(format!(
                "APP_SWITCH_REQUIRES_ATTACH: this platform binds one app per session; \
                 re-attach with app '{name}'"
            ));
        }
        let app = self
            .shared
            .apps
            .iter()
            .find(|app| app.name == name)
            .cloned()
            .ok_or_else(|| format!("unknown app '{name}'"))?;
        let app_id = app
            .platform_id(platform)
            .map(str::to_string)
            .ok_or_else(|| {
                format!("NOT_SUPPORTED: app '{name}' has no id for platform '{platform}'")
            })?;
        if !attachment.has(Capability::AppControl) {
            return Err("NOT_SUPPORTED: the executor does not advertise APP_CONTROL".to_string());
        }
        attachment.control_session().await?;
        let timeout_ms = u32::try_from(self.shared.config.timeout_default_ms).unwrap_or(u32::MAX);
        let command = Command::AppControl {
            op,
            clear_data: false,
            app_id,
        };
        let Some(session) = attachment.app_session.as_ref() else {
            return Err("the agent session is unavailable".to_string());
        };
        match session
            .send(&command, timeout_ms, self.shared.config.command_grace_ms)
            .await
        {
            Ok(outcome) if outcome.ok => {}
            Ok(outcome) => {
                let detail = outcome
                    .error
                    .map(|error| format!("{}: {}", error.code.as_str(), error.message))
                    .unwrap_or_else(|| "the executor reported a failed app command".to_string());
                return Err(detail);
            }
            Err(error) => return Err(error.to_string()),
        }
        let switched_to = match op {
            AppOp::Launch | AppOp::Activate | AppOp::Restart => Some(name.clone()),
            AppOp::Background => None,
            AppOp::Terminate if !switching => None,
            AppOp::Terminate => attachment.current_app.clone(),
        };
        attachment.current_app = switched_to;
        {
            let mut status = self.shared.status();
            status.app = attachment.current_app.clone();
            status.error = None;
            self.shared.set_status(status);
        }
        // The screen changed: capture immediately instead of waiting a tick.
        if let Err(error) = self.poll(false).await {
            let mut status = self.shared.status();
            status.error = Some(error);
            self.shared.set_status(status);
        }
        Ok(())
    }

    /// Open an OS panel on the attached device. Capability-gated; an executor
    /// that cannot honestly comply answers `UNSUPPORTED_ACTION` over the wire.
    async fn system(&mut self, action: SystemAction) -> Result<(), String> {
        self.ensure_interactive("system control").await?;
        let Some(attachment) = self.attachment.as_mut() else {
            return Err("no device is attached".to_string());
        };
        if !attachment.has(Capability::SystemControl) {
            return Err(
                "NOT_SUPPORTED: the executor does not advertise SYSTEM_CONTROL".to_string(),
            );
        }
        attachment.control_session().await?;
        let timeout_ms = u32::try_from(self.shared.config.timeout_default_ms).unwrap_or(u32::MAX);
        let command = Command::SystemControl { action };
        let Some(session) = attachment.app_session.as_ref() else {
            return Err("the agent session is unavailable".to_string());
        };
        match session
            .send(&command, timeout_ms, self.shared.config.command_grace_ms)
            .await
        {
            Ok(outcome) if outcome.ok => {}
            Ok(outcome) => {
                let detail = outcome
                    .error
                    .map(|error| format!("{}: {}", error.code.as_str(), error.message))
                    .unwrap_or_else(|| "the executor reported a failed system command".to_string());
                return Err(detail);
            }
            Err(error) => return Err(error.to_string()),
        }
        // The OS panel is now foreground: the app selection no longer names
        // the screen, so clear it and let snapshots follow the system surface.
        attachment.current_app = None;
        {
            let mut status = self.shared.status();
            status.app = None;
            status.error = None;
            self.shared.set_status(status);
        }
        if let Err(error) = self.poll(false).await {
            tracing::debug!(%error, "post-system snapshot failed");
        }
        Ok(())
    }

    /// Detach after a fatal session failure and keep a clear status error so
    /// the next call reports the dropped channel instead of hanging (#153).
    async fn detach_with_error(&mut self, message: String) -> String {
        self.detach().await;
        let detail = format!("{message}; the inspector detached to recover. Re-attach to retry");
        let mut status = self.shared.status();
        status.error = Some(detail.clone());
        self.shared.set_status(status);
        detail
    }

    fn transport_failure(&self) -> Option<String> {
        self.attachment
            .as_ref()
            .and_then(|attachment| attachment.transport.failure_reason())
    }

    async fn check_transport(&mut self) -> Result<(), String> {
        let Some(reason) = self.transport_failure() else {
            return Ok(());
        };
        let message = self
            .detach_with_error(format!("the device runner stopped: {reason}"))
            .await;
        Err(message)
    }

    async fn rpc_error(&mut self, error: String) -> String {
        match self.transport_failure() {
            Some(reason) => {
                self.detach_with_error(format!("{error}; device runner stopped: {reason}"))
                    .await
            }
            None => error,
        }
    }

    /// Reject device-changing actions while a run owns the device read-only
    /// (mirrors the input path's `LEASE_READONLY`).
    async fn ensure_interactive(&mut self, what: &str) -> Result<(), String> {
        self.sync_lease().await?;
        self.check_transport().await?;
        if let Some(lease) = self.shared.status().lease {
            if lease.mode == "readonly" {
                let owner = lease.owner.unwrap_or_else(|| "a run".to_string());
                return Err(format!(
                    "LEASE_READONLY: run '{owner}' owns the device; {what} is disabled"
                ));
            }
        }
        Ok(())
    }

    /// Reconcile the inspector's interactive lease with the run lease on the
    /// attached device (INS-R2). Called on every actor tick and before input,
    /// so a scheduled/background run preempts an interactive inspector without
    /// a second device connection.
    async fn sync_lease(&mut self) -> Result<(), String> {
        let Some(device) = self
            .attachment
            .as_ref()
            .map(|attachment| attachment.device.name.clone())
        else {
            return Ok(());
        };
        let store = JobStore::new(&self.shared.home);
        let run = lease::run_owner(&store, &device);
        let action = run_conflict_action(
            self.shared.config.inspector.run_conflict,
            run.as_ref().map(|run| run.job.as_str()),
        );
        match action {
            RunConflictAction::Keep => {
                let file_readonly = self
                    .attachment
                    .as_ref()
                    .and_then(|attachment| attachment.lease.mode())
                    == Some(lease::LeaseMode::Readonly);
                let status_readonly = self
                    .shared
                    .status()
                    .lease
                    .as_ref()
                    .is_some_and(|lease| lease.mode == "readonly");
                if file_readonly || status_readonly {
                    if let Some(attachment) = self.attachment.as_ref() {
                        attachment.lease.set_mode(lease::LeaseMode::Interactive)?;
                    }
                    self.set_lease_status("interactive", None);
                }
                Ok(())
            }
            RunConflictAction::Readonly => {
                let owner = run.map(|run| run.job);
                let file_readonly = self
                    .attachment
                    .as_ref()
                    .and_then(|attachment| attachment.lease.mode())
                    == Some(lease::LeaseMode::Readonly);
                let status_matches = self
                    .shared
                    .status()
                    .lease
                    .as_ref()
                    .is_some_and(|lease| lease.mode == "readonly" && lease.owner == owner);
                if !file_readonly || !status_matches {
                    if let Some(attachment) = self.attachment.as_ref() {
                        attachment.lease.set_mode(lease::LeaseMode::Readonly)?;
                    }
                    self.set_lease_status("readonly", owner);
                }
                Ok(())
            }
            RunConflictAction::Detach => {
                let owner = run.map(|run| run.job).unwrap_or_default();
                self.detach().await;
                let mut status = self.shared.status();
                status.error = Some(format!(
                    "detached: run '{owner}' took the device (inspector.run_conflict=exclusive)"
                ));
                self.shared.set_status(status);
                Ok(())
            }
        }
    }

    fn set_lease_status(&self, mode: &str, owner: Option<String>) {
        let mut status = self.shared.status();
        if status
            .lease
            .as_ref()
            .is_some_and(|lease| lease.mode == mode && lease.owner == owner)
        {
            return;
        }
        status.lease = Some(LeaseStatus {
            mode: mode.to_string(),
            owner,
        });
        self.shared.set_status(status);
    }

    fn connection(
        &self,
    ) -> Result<(InspectorClient, String, DeviceConfig, Option<FlutterLayerB>), String> {
        let Some(attachment) = self.attachment.as_ref() else {
            return Err("no device is attached".to_string());
        };
        Ok((
            attachment.inspector.clone(),
            attachment.session_id.clone(),
            attachment.device.clone(),
            attachment.bridge.clone(),
        ))
    }

    async fn poll(&mut self, include_screenshot: bool) -> Result<(), String> {
        self.check_transport().await?;
        let (inspector, session_id, device, bridge) = self.connection()?;
        let webview = self
            .attachment
            .as_ref()
            .map(|attachment| Arc::clone(&attachment.webview))
            .ok_or_else(|| "no device is attached".to_string())?;
        let result = Snapshotter {
            shared: Arc::clone(&self.shared),
            inspector,
            session_id,
            device,
            bridge,
            webview,
            alive: Arc::new(AtomicBool::new(true)),
        }
        .poll(include_screenshot)
        .await;
        match result {
            Ok(()) => Ok(()),
            Err(error) if error.contains("timed out") => Err(self.detach_with_error(error).await),
            Err(error) => Err(self.rpc_error(error).await),
        }
    }

    /// Acquisition taken by the actor ticker. While in-page push is proven
    /// active the watcher owns acquisition, so the ticker stays idle: push
    /// supplies both change-driven and periodic refreshes (INS-R3). Lease
    /// reconciliation still runs on every tick (INS-R2).
    async fn tick(&mut self) -> Result<(), String> {
        self.sync_lease().await?;
        self.check_transport().await?;
        let Some(attachment) = self.attachment.as_ref() else {
            return Ok(());
        };
        if !poll_on_tick(attachment.push.load(Ordering::Relaxed)) {
            return Ok(());
        }
        self.poll(false).await
    }

    async fn input(
        &mut self,
        mut request: pb::InspectorInputRequest,
    ) -> Result<pb::InspectorInputResponse, String> {
        self.sync_lease().await?;
        self.check_transport().await?;
        if let Some(lease) = self.shared.status().lease {
            if lease.mode == "readonly" {
                let owner = lease.owner.unwrap_or_else(|| "a run".to_string());
                return Err(format!(
                    "LEASE_READONLY: run '{owner}' owns the device; inspector input is disabled"
                ));
            }
        }
        let (inspector, session_id, _, _) = self.connection()?;
        let layer = self.shared.status().layer;
        let snapshot = self.shared.latest_snapshot();
        let focus = prepare_layer_b_input(&mut request, layer.as_deref(), snapshot.as_deref())?;
        if let Some(point) = focus {
            // Layer B has no native node for the agent to focus. Tap the
            // logical center first so the following type reaches that field.
            let tap = pb::InspectorInputRequest {
                kind: pb::InspectorInputKind::Tap as i32,
                x: point.x,
                y: point.y,
                ..Default::default()
            };
            match tokio::time::timeout(SNAPSHOT_TIMEOUT, inspector.input(&session_id, tap)).await {
                Ok(Ok(response)) if !response.ok => {
                    tracing::debug!(
                        "Layer B focus tap was rejected; typing into the current focus"
                    );
                }
                Ok(Err(error)) => {
                    tracing::debug!(%error, "Layer B focus tap failed; typing into the current focus");
                }
                Err(_) => {
                    tracing::debug!("Layer B focus tap timed out; typing into the current focus");
                }
                Ok(Ok(_)) => {}
            }
        }
        // INS-R7: WebView DOM nodes and points inside a bridged WebView go
        // through the connector's CDP input path, not the native agent.
        let webview_input = if layer.as_deref() == Some("b") {
            None
        } else {
            let webview = self
                .attachment
                .as_ref()
                .map(|attachment| Arc::clone(&attachment.webview));
            match webview {
                Some(webview) => {
                    webview
                        .lock()
                        .await
                        .route_input(&mut request, snapshot.as_deref())
                        .await
                }
                None => None,
            }
        };
        if let Some(mut response) = webview_input {
            if response.ok {
                match self.poll(false).await {
                    Ok(()) => {
                        if let Some(latest) = self.shared.latest_snapshot() {
                            response.rev = latest.rev;
                        }
                    }
                    Err(error) => tracing::debug!(%error, "post-input snapshot failed"),
                }
            }
            return Ok(response);
        }
        let response =
            match tokio::time::timeout(SNAPSHOT_TIMEOUT, inspector.input(&session_id, request))
                .await
            {
                Ok(Ok(response)) => response,
                Ok(Err(error)) => return Err(self.rpc_error(error.to_string()).await),
                Err(_) => {
                    return Err(self
                        .detach_with_error("input action timed out".to_string())
                        .await)
                }
            };
        if let Err(error) = self.poll(false).await {
            tracing::debug!(%error, "post-input snapshot failed");
        }
        Ok(response)
    }

    /// Capture one frame without acquiring a tree. The Web UI polls the
    /// screenshot independently; avoiding a full traversal keeps the device
    /// actor free for snapshot polls (TASK-INSPECTOR 6 / 10.2).
    async fn screenshot(&mut self) -> Result<pb::InspectorSnapshotResponse, String> {
        self.check_transport().await?;
        let (inspector, session_id, _, _) = self.connection()?;
        let request = pb::InspectorSnapshotRequest {
            include_system_ui: false,
            min_visible_fraction: 0.0,
            max_nodes: 0,
            max_depth: 0,
            include_raw: false,
            include_screenshot: true,
            screenshot_only: true,
            screenshot_scale: u32::from(self.shared.config.inspector.screenshot_scale),
            include_widgets: false,
            // A screenshot-only frame is a screen capture: it has no tree, so
            // it does not select a capture bundle (I-230).
            app_ids: Vec::new(),
        };
        match tokio::time::timeout(SNAPSHOT_TIMEOUT, inspector.snapshot(&session_id, request)).await
        {
            Ok(Ok(response)) => Ok(response),
            Ok(Err(error)) => Err(self.rpc_error(error.to_string()).await),
            Err(_) => Err(self
                .detach_with_error("screenshot acquisition timed out".to_string())
                .await),
        }
    }
}

async fn connect(
    shared: Arc<Shared>,
    device: DeviceConfig,
    app: Option<&AppConfig>,
    lease: lease::InspectorGuard,
) -> Result<Attachment, String> {
    let mut transport = transport_for(device.platform);
    let endpoint = transport
        .prepare(&device, app)
        .await
        .map_err(|error| error.to_string())?;
    // INS-6.2: open the opt-in Flutter Layer B path before the app launches so
    // the first post-launch snapshot can already use it. A missing bridge is
    // not an attachment error: Layer A remains the default.
    let bridge = prepare_flutter_layer_b(&mut transport, &device).await;
    let app_entry = app.and_then(|app| app.platform_with_fallback(device.platform));
    // INS-R7: the Android transport forwards the app's WebView DevTools
    // socket on demand; other transports have no WebView bridge.
    let webview = Arc::new(tokio::sync::Mutex::new(WebViewManager::new(
        device.platform,
        transport.webview_bridge(),
        app_entry.and_then(|entry| entry.id.clone()),
        shared.config.inspector.min_visible_fraction(),
    )));
    let token = crate::cli::agent_token();
    let agent = match AgentClient::connect_retry(
        endpoint.address(),
        Duration::from_millis(shared.config.agent_start_timeout_ms),
    )
    .await
    {
        Ok(agent) => agent.with_token(token.clone()),
        Err(error) => {
            let _ = transport.teardown().await;
            return Err(error.to_string());
        }
    };
    let mut params = HandshakeParams::new(
        device.name.clone(),
        device.platform,
        transport.target_endpoint(&device),
        env!("CARGO_PKG_VERSION"),
    );
    params.app_id = app_entry.and_then(|entry| entry.id.clone());
    params.app_url = app_entry.and_then(|entry| entry.url.clone());
    params.auth_token = token.clone();
    params.options = handshake_options(&device, app, &shared.config);
    let handshake = match agent.handshake(&params).await {
        Ok(handshake) => handshake,
        Err(error) => {
            let _ = transport.teardown().await;
            return Err(error.to_string());
        }
    };
    if !handshake.has_capability(Capability::Inspector) {
        let _ = agent.shutdown_session(&handshake.session_id, false).await;
        let _ = transport.teardown().await;
        return Err(
            "NOT_SUPPORTED: the executor did not advertise the INSPECTOR capability".to_string(),
        );
    }

    // Open the configured app under test before the first snapshot. The
    // inspector shares the `Agent` session id, so the `Session` stream that
    // carries `AppControl` stays open for the whole attachment: ending it
    // releases the session and the `Inspector` RPCs would be rejected.
    let app_id = app_entry.and_then(|entry| entry.id.clone());
    let mut app_session = None;
    let mut current_app = None;
    if let Some(app_id) = app_id.filter(|id| !id.is_empty()) {
        if !handshake.has_capability(Capability::AppControl) {
            let _ = agent.shutdown_session(&handshake.session_id, false).await;
            let _ = transport.teardown().await;
            return Err(format!(
                "NOT_SUPPORTED: the executor does not advertise APP_CONTROL, so the app \
                 under test '{app_id}' cannot be opened"
            ));
        }
        let session = match agent
            .open_session(&handshake.session_id, SessionOptions::default())
            .await
        {
            Ok(session) => session,
            Err(error) => {
                let _ = agent.shutdown_session(&handshake.session_id, false).await;
                let _ = transport.teardown().await;
                return Err(format!(
                    "cannot open the agent session to launch '{app_id}': {error}"
                ));
            }
        };
        let timeout_ms = u32::try_from(shared.config.timeout_default_ms).unwrap_or(u32::MAX);
        let launch = Command::AppControl {
            op: AppOp::Launch,
            clear_data: false,
            app_id: String::new(),
        };
        match session
            .send(&launch, timeout_ms, shared.config.command_grace_ms)
            .await
        {
            Ok(outcome) if outcome.ok => {
                tracing::info!(device = %device.name, app = %app_id, "opened the app under test");
                current_app = app.map(|app| app.name.clone());
                app_session = Some(session);
            }
            Ok(outcome) => {
                let detail = outcome
                    .error
                    .map(|error| format!("{}: {}", error.code.as_str(), error.message))
                    .unwrap_or_else(|| "the executor reported a failed launch".to_string());
                let _ = session.shutdown(false).await;
                let _ = transport.teardown().await;
                return Err(format!(
                    "cannot open the app under test '{app_id}': {detail}"
                ));
            }
            Err(error) => {
                let _ = session.shutdown(false).await;
                let _ = transport.teardown().await;
                return Err(format!(
                    "cannot open the app under test '{app_id}': {error}"
                ));
            }
        }
    }

    let inspector = match InspectorClient::connect(endpoint.address()).await {
        Ok(inspector) => inspector.with_token(token),
        Err(error) => {
            if let Some(session) = app_session.as_ref() {
                let _ = session.shutdown(false).await;
            } else {
                let _ = agent.shutdown_session(&handshake.session_id, false).await;
            }
            let _ = transport.teardown().await;
            return Err(error.to_string());
        }
    };
    let push = Arc::new(AtomicU8::new(PUSH_PROBING));
    let watch = spawn_watch(
        Arc::clone(&shared),
        inspector.clone(),
        handshake.session_id.clone(),
        device.clone(),
        bridge.clone(),
        Arc::clone(&webview),
        Arc::clone(&push),
    );
    Ok(Attachment {
        device,
        transport,
        agent,
        session_id: handshake.session_id,
        capabilities: handshake.capabilities.clone(),
        app_session,
        current_app,
        inspector,
        bridge,
        webview,
        push,
        _watch: watch,
        lease,
    })
}

/// Resolve the opt-in Flutter Layer B endpoint (INS-6.2).
///
/// Flutter web stays on Layer A: the package's socket bridge is a no-op there
/// and the connector reads the semantics DOM directly. On Android the
/// transport forwards the device's loopback bridge port; other platforms use
/// an explicit `IMPRESARIO_FLUTTER_BRIDGE=host:port` endpoint. Every failure
/// degrades to Layer A instead of failing the attachment.
async fn prepare_flutter_layer_b(
    transport: &mut Box<dyn DeviceTransport>,
    device: &DeviceConfig,
) -> Option<FlutterLayerB> {
    if device.platform == Platform::Web {
        return None;
    }
    let token = flutter_bridge_token();
    match flutter_bridge_config() {
        FlutterBridgeConfig::Disabled => None,
        FlutterBridgeConfig::Endpoint(endpoint) => {
            tracing::debug!(
                device = %device.name,
                %endpoint,
                "using the configured Flutter bridge endpoint"
            );
            Some(FlutterLayerB::new(endpoint, token))
        }
        FlutterBridgeConfig::DeviceForward => {
            match transport.prepare_flutter_bridge(device).await {
                Ok(Some(endpoint)) => {
                    tracing::debug!(
                        device = %device.name,
                        %endpoint,
                        "forwarded the Flutter bridge port"
                    );
                    Some(FlutterLayerB::new(endpoint, token))
                }
                Ok(None) => None,
                Err(error) => {
                    tracing::debug!(
                        device = %device.name,
                        %error,
                        "Flutter bridge forwarding unavailable; using Layer A"
                    );
                    None
                }
            }
        }
    }
}

fn handshake_options(
    device: &DeviceConfig,
    app: Option<&AppConfig>,
    config: &ImpresarioConfig,
) -> BTreeMap<String, String> {
    let mut options = BTreeMap::new();
    options.insert(
        "cdp_backend".to_string(),
        device.options.cdp_backend.as_str().to_string(),
    );
    options.insert(
        "key_dispatch".to_string(),
        device.options.key_dispatch.as_str().to_string(),
    );
    options.insert(
        "clear_app_data".to_string(),
        app.is_some_and(|app| app.options.clear_data).to_string(),
    );
    options.insert(
        "animations_disabled".to_string(),
        device.options.animations_disabled.to_string(),
    );
    if let Some(page_match) = &device.options.page_match {
        options.insert("page_match".to_string(), page_match.clone());
    }
    options.insert(
        "poll_interval_ms".to_string(),
        config.poll_interval_ms.to_string(),
    );
    options.insert(
        "scroll_max_attempts".to_string(),
        config.scroll_max_attempts.to_string(),
    );
    options.insert(
        "focus_max_steps".to_string(),
        config.focus_max_steps.to_string(),
    );
    // INS-R3: only the inspector session needs the page change binding.
    options.insert("inspector_push".to_string(), "true".to_string());
    options
}

async fn run_actor(
    shared: Arc<Shared>,
    mut receiver: mpsc::UnboundedReceiver<DeviceCommand>,
    initial: Option<String>,
) {
    let mut actor = Actor {
        shared: Arc::clone(&shared),
        attachment: None,
    };
    if let Some(name) = initial {
        if let Err(error) = actor.attach(&name, None).await {
            let mut status = actor.shared.status();
            status.error = Some(error);
            actor.shared.set_status(status);
        }
    }
    let mut ticker = tokio::time::interval(shared.config.inspector.poll_interval());
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            biased;
            command = receiver.recv() => {
                let Some(command) = command else {
                    break;
                };
                match command {
                    DeviceCommand::Attach { name, app, reply } => {
                        let result = actor.attach(&name, app).await;
                        let _ = reply.send(result);
                    }
                    DeviceCommand::Detach { reply } => {
                        actor.detach().await;
                        let _ = reply.send(Ok(()));
                    }
                    DeviceCommand::SetApp { app, op, reply } => {
                        let result = actor.set_app(app, op).await;
                        let _ = reply.send(result);
                    }
                    DeviceCommand::System { action, reply } => {
                        let result = actor.system(action).await;
                        let _ = reply.send(result);
                    }
                    DeviceCommand::Input { request, reply } => {
                        let result = actor.input(request).await;
                        let _ = reply.send(result);
                    }
                    DeviceCommand::Screenshot { reply } => {
                        let result = actor.screenshot().await;
                        let _ = reply.send(result);
                    }
                    DeviceCommand::Stop => break,
                }
            }
            _ = ticker.tick() => {
                // Freeze is a client-side view state (TASK-INSPECTOR 10.4):
                // the server keeps acquiring so unfreeze can catch up with a
                // full snapshot immediately.
                if let Err(error) = actor.tick().await {
                    let mut status = actor.shared.status();
                    status.error = Some(error);
                    actor.shared.set_status(status);
                }
            }
        }
    }
    actor.detach().await;
}

/// `impresario inspector` entry point.
pub fn run(
    home: Home,
    base: PathBuf,
    config_path: PathBuf,
    devices_path: PathBuf,
    args: &InspectorArgs,
) -> i32 {
    if let Some(command) = &args.command {
        match command {
            InspectorCommand::Status { json } => return status_command(&home, *json),
            InspectorCommand::Bench {
                samples,
                nodes,
                scenario,
                device,
                json,
            } => return bench_command(*samples, *nodes, scenario, device.as_deref(), *json),
        }
    }
    let config_outcome = crate::cli::load_effective_config(&base, &config_path);
    crate::render::eprint_all(&config_outcome.diagnostics);
    let Some(config) = config_outcome.config else {
        eprintln!(
            "inspector: configuration errors in {}",
            config_path.display()
        );
        return crate::cli::EXIT_USAGE;
    };
    let devices_outcome = config::load_devices_merged(&devices_path);
    crate::render::eprint_all(&devices_outcome.diagnostics);
    let Some(devices) = devices_outcome.config else {
        eprintln!(
            "inspector: configuration errors in {}",
            devices_path.display()
        );
        return crate::cli::EXIT_USAGE;
    };
    if devices.devices.is_empty() {
        eprintln!(
            "inspector: no devices configured (see {})",
            devices_path.display()
        );
        return crate::cli::EXIT_USAGE;
    }
    let apps_outcome = apps::load_apps_merged(&base.join("impresario.apps.config"));
    crate::render::eprint_all(&apps_outcome.diagnostics);
    let apps = apps_outcome
        .config
        .map(|config| config.apps)
        .unwrap_or_default();

    let listen = args
        .listen
        .clone()
        .unwrap_or_else(|| config.inspector.listen.clone());
    let bind_ip: IpAddr = match listen.parse() {
        Ok(ip) => ip,
        Err(error) => {
            eprintln!("inspector: invalid bind address '{listen}': {error}");
            return crate::cli::EXIT_USAGE;
        }
    };
    let loopback = bind_ip.is_loopback();
    let token = args
        .token
        .clone()
        .or_else(|| (!config.inspector.token.is_empty()).then(|| config.inspector.token.clone()))
        .filter(|value| !value.is_empty());
    if !loopback && token.is_none() {
        eprintln!(
            "inspector: {bind_ip} is not a loopback address; pass --token (or set inspector.token)"
        );
        return crate::cli::EXIT_USAGE;
    }
    let port = args.port.unwrap_or(config.inspector.port);
    let listener = match bind_listener(bind_ip, port) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("inspector: cannot bind {bind_ip}:{port}: {error}");
            return crate::cli::EXIT_INFRA;
        }
    };
    if let Err(error) = listener.set_nonblocking(true) {
        eprintln!("inspector: cannot configure the listener: {error}");
        return crate::cli::EXIT_INFRA;
    }
    let actual_port = listener
        .local_addr()
        .map(|address| address.port())
        .unwrap_or(port);
    let host = match bind_ip {
        IpAddr::V4(ip) if ip.is_unspecified() => "127.0.0.1".to_string(),
        IpAddr::V6(ip) if ip.is_unspecified() => "[::1]".to_string(),
        IpAddr::V6(_) => format!("[{bind_ip}]"),
        IpAddr::V4(_) => bind_ip.to_string(),
    };
    let url = format!("http://{host}:{actual_port}/");
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("inspector: cannot start the async runtime: {error}");
            return crate::cli::EXIT_INFRA;
        }
    };
    let (commands, receiver) = mpsc::unbounded_channel();
    let shared = Arc::new(Shared::new(
        home.clone(),
        base.clone(),
        config.clone(),
        devices.devices.clone(),
        apps,
        args.app.clone(),
        token.clone(),
        listen,
        actual_port,
        loopback,
        url.clone(),
        commands,
        runtime.handle().clone(),
    ));
    let initial = args
        .device
        .clone()
        .or_else(|| devices.devices.first().map(|device| device.name.clone()));
    runtime.spawn(run_actor(Arc::clone(&shared), receiver, initial));
    if let Err(error) = write_state_file(&shared) {
        eprintln!("inspector: cannot write the inspector state file: {error}");
    }
    println!("impresario inspector: listening on {url}");
    if !loopback {
        println!(
            "impresario inspector: non-loopback bind; bearer token required (see {})",
            home.inspector_state_path().display()
        );
    }
    eprintln!("impresario inspector: workspace {}", base.display());
    if args.open {
        if let Err(error) = crate::web::open_url(&url) {
            eprintln!("inspector: cannot open the browser: {error}");
        }
    }
    let shutdown = Arc::new(AtomicBool::new(false));
    start_scene_watcher(Arc::clone(&shared), Arc::clone(&shutdown));
    let ctrl_c_shutdown = Arc::clone(&shutdown);
    runtime.spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            ctrl_c_shutdown.store(true, Ordering::Relaxed);
        }
    });
    serve(&listener, Arc::clone(&shared), Arc::clone(&shutdown));
    shutdown.store(true, Ordering::Relaxed);
    let _ = shared.commands.send(DeviceCommand::Stop);
    runtime.shutdown_timeout(Duration::from_secs(2));
    let _ = std::fs::remove_file(home.inspector_state_path());
    crate::cli::EXIT_OK
}

/// Run the scene-file watcher until the inspector shuts down.
fn start_scene_watcher(shared: Arc<Shared>, shutdown: Arc<AtomicBool>) {
    let spawned = std::thread::Builder::new()
        .name("impresario-inspector-scenes".to_string())
        .spawn(move || {
            while !shutdown.load(Ordering::Relaxed) {
                shared.poll_scene_watch();
                std::thread::sleep(SCENE_WATCH_POLL);
            }
        });
    if spawned.is_err() {
        eprintln!("inspector: cannot start the scene file watcher");
    }
}

fn bind_listener(bind_ip: IpAddr, port: u16) -> std::io::Result<TcpListener> {
    match TcpListener::bind(SocketAddr::new(bind_ip, port)) {
        Ok(listener) => Ok(listener),
        Err(error)
            if error.kind() == std::io::ErrorKind::AddrInUse && port != 0 && port < u16::MAX =>
        {
            for offset in 1..=20u16 {
                let Some(candidate) = port.checked_add(offset) else {
                    break;
                };
                if let Ok(listener) = TcpListener::bind(SocketAddr::new(bind_ip, candidate)) {
                    return Ok(listener);
                }
            }
            TcpListener::bind(SocketAddr::new(bind_ip, 0))
        }
        Err(error) => Err(error),
    }
}

fn serve(listener: &TcpListener, shared: Arc<Shared>, shutdown: Arc<AtomicBool>) {
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                if !try_enter(&shared) {
                    let mut stream = stream;
                    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
                    let response = crate::web::http::Response::error(
                        503,
                        "busy",
                        "the inspector has too many open connections",
                    );
                    let _ = crate::web::http::write_response(&mut stream, &response, false);
                    continue;
                }
                let connection_state = Arc::clone(&shared);
                let spawned = std::thread::Builder::new()
                    .name("impresario-inspector".to_string())
                    .spawn(move || {
                        handle_connection(stream, &connection_state);
                        connection_state.connections.fetch_sub(1, Ordering::AcqRel);
                    });
                if spawned.is_err() {
                    shared.connections.fetch_sub(1, Ordering::AcqRel);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => {
                eprintln!("inspector: accept failed: {error}");
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

fn try_enter(shared: &Shared) -> bool {
    let mut current = shared.connections.load(Ordering::Relaxed);
    loop {
        if current >= MAX_CONNECTIONS {
            return false;
        }
        match shared.connections.compare_exchange_weak(
            current,
            current + 1,
            Ordering::AcqRel,
            Ordering::Relaxed,
        ) {
            Ok(_) => return true,
            Err(observed) => current = observed,
        }
    }
}

fn handle_connection(mut stream: TcpStream, shared: &Shared) {
    // Accepted sockets inherit the listener's non-blocking flag on Windows;
    // restore blocking mode so a separately-sent request body is awaited.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_nodelay(true);
    let request = match crate::web::http::read_request(&mut stream) {
        Ok(request) => request,
        Err(error) => {
            let _ = crate::web::http::write_response(&mut stream, &error.response(), false);
            return;
        }
    };
    if request.method == "GET" && request.path == "/api/events" {
        api::serve_events(&mut stream, shared, &request);
        return;
    }
    let head_only = request.method == "HEAD";
    let response = api::handle(shared, &request);
    let _ =
        crate::web::http::write_response_with_csp(&mut stream, &response, head_only, INSPECTOR_CSP);
    let _ = stream.flush();
}

#[derive(Debug, Serialize)]
struct StateFile {
    url: String,
    bind: String,
    port: u16,
    token: Option<String>,
    device: Option<String>,
    platform: Option<String>,
    workspace: String,
    pid: u32,
    version: String,
    started_at: String,
}

fn write_state_file(shared: &Shared) -> Result<(), String> {
    let status = shared.status();
    let state = StateFile {
        url: shared.url.clone(),
        bind: shared.bind.clone(),
        port: shared.port,
        token: shared.token.clone(),
        device: status.device,
        platform: status.platform,
        workspace: shared.base.display().to_string(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        started_at: shared.started_at.clone(),
    };
    let _ = shared.home.ensure_dirs();
    let path = shared.home.inspector_state_path();
    let bytes = serde_json::to_vec_pretty(&state).map_err(|error| error.to_string())?;
    std::fs::write(&path, bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    restrict_state_file(&path);
    Ok(())
}

#[cfg(unix)]
fn restrict_state_file(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt as _;
    if let Ok(metadata) = std::fs::metadata(path) {
        let mut permissions = metadata.permissions();
        permissions.set_mode(0o600);
        let _ = std::fs::set_permissions(path, permissions);
    }
}

#[cfg(not(unix))]
fn restrict_state_file(_path: &std::path::Path) {}

fn status_command(home: &Home, json_output: bool) -> i32 {
    let path = home.inspector_state_path();
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!(
                "inspector: no running inspector ({}: {error}); start one with `impresario inspector`",
                path.display()
            );
            return crate::cli::EXIT_INFRA;
        }
    };
    let state: Value = match serde_json::from_str(&source) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("inspector: cannot parse {}: {error}", path.display());
            return crate::cli::EXIT_INFRA;
        }
    };
    let Some(url) = state.get("url").and_then(Value::as_str) else {
        eprintln!("inspector: {} has no url", path.display());
        return crate::cli::EXIT_INFRA;
    };
    let token = state.get("token").and_then(Value::as_str);
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(3))
        .build();
    let mut request = agent.get(&format!("{}/healthz", url.trim_end_matches('/')));
    if let Some(token) = token.filter(|value| !value.is_empty()) {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let response = match request.call() {
        Ok(response) => response,
        Err(error) => {
            eprintln!("inspector: {url} is not reachable ({error}); the process may have exited");
            return crate::cli::EXIT_INFRA;
        }
    };
    let text = match response.into_string() {
        Ok(text) => text,
        Err(error) => {
            eprintln!("inspector: cannot read the health response: {error}");
            return crate::cli::EXIT_INFRA;
        }
    };
    let body: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("inspector: invalid health response: {error}");
            return crate::cli::EXIT_INFRA;
        }
    };
    if json_output {
        match serde_json::to_string_pretty(&body) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("inspector: cannot print status: {error}");
                return crate::cli::EXIT_INFRA;
            }
        }
        return crate::cli::EXIT_OK;
    }
    let device = body
        .get("device")
        .and_then(Value::as_str)
        .unwrap_or("(none)");
    let platform = body.get("platform").and_then(Value::as_str).unwrap_or("-");
    let rev = body.get("rev").and_then(Value::as_u64).unwrap_or(0);
    let nodes = body.get("nodes").and_then(Value::as_u64).unwrap_or(0);
    println!("inspector: {url}");
    println!("device: {device} ({platform})  rev: {rev}  nodes: {nodes}");
    if let Some(mode) = body.pointer("/lease/mode").and_then(Value::as_str) {
        let owner = body
            .pointer("/lease/owner")
            .and_then(Value::as_str)
            .map_or(String::new(), |owner| format!(" (run {owner})"));
        println!("lease: {mode}{owner}");
    }
    if let Some(error) = body.get("error").and_then(Value::as_str) {
        println!("last error: {error}");
    }
    crate::cli::EXIT_OK
}

const BENCH_MAX_SAMPLES: usize = 10_000;
const BENCH_MAX_NODES: usize = 20_000;
const BENCH_COLUMNS: usize = 32;
const BENCH_CELL_HEIGHT: f32 = 36.0;
const BENCH_VIEWPORT: (f32, f32) = (1280.0, 720.0);
const BENCH_NOTE: &str =
    "mock pipeline over synthetic snapshots; browser paint, transport and device CPU are measured \
     only by the manual device procedure";

/// One measured stage distribution, in microseconds.
#[derive(Debug, Clone, Serialize)]
struct BenchStage {
    p50_us: u64,
    p95_us: u64,
    p99_us: u64,
    mean_us: u64,
}

/// The hardware-free pipeline report printed by `impresario inspector bench`.
#[derive(Debug, Clone, Serialize)]
struct BenchReport {
    scenario: String,
    device: String,
    samples: usize,
    synthetic_nodes: usize,
    nodes_total: usize,
    nodes_in_view: usize,
    snapshot_bytes: usize,
    update_bytes: usize,
    compact_bytes: usize,
    update_kind: String,
    cpu_us_per_sample: u64,
    stages: BTreeMap<String, BenchStage>,
    event_to_render: BenchStage,
    note: String,
}

fn bench_command(
    samples: usize,
    nodes: usize,
    scenario: &str,
    device: Option<&str>,
    json_output: bool,
) -> i32 {
    let report = match bench_report(samples, nodes, scenario, device) {
        Ok(report) => report,
        Err(message) => {
            eprintln!("inspector bench: {message}");
            return crate::cli::EXIT_USAGE;
        }
    };
    if json_output {
        match serde_json::to_string_pretty(&report) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("inspector bench: cannot print the report: {error}");
                return crate::cli::EXIT_INFRA;
            }
        }
        return crate::cli::EXIT_OK;
    }
    print_bench_report(&report);
    crate::cli::EXIT_OK
}

fn bench_report(
    samples: usize,
    nodes: usize,
    scenario: &str,
    device: Option<&str>,
) -> Result<BenchReport, String> {
    if !(1..=BENCH_MAX_SAMPLES).contains(&samples) {
        return Err(format!(
            "--samples must be between 1 and {BENCH_MAX_SAMPLES}"
        ));
    }
    if !(1..=BENCH_MAX_NODES).contains(&nodes) {
        return Err(format!("--nodes must be between 1 and {BENCH_MAX_NODES}"));
    }
    if !matches!(scenario, "scroll" | "navigate" | "modal") {
        return Err("--scenario must be scroll, navigate or modal".to_string());
    }

    let screen = ScreenInfo::logical(BENCH_VIEWPORT);
    let options = PruningOptions::for_screen(&screen);
    let mut prev = mock_snapshot(scenario, nodes, 0);
    prune_snapshot(&mut prev, options);

    let mut acquisition = Vec::with_capacity(samples);
    let mut pruning = Vec::with_capacity(samples);
    let mut diffing = Vec::with_capacity(samples);
    let mut applying = Vec::with_capacity(samples);
    let mut compacting = Vec::with_capacity(samples);
    let mut serializing = Vec::with_capacity(samples);
    let mut rendering = Vec::with_capacity(samples);
    let mut cpu = Vec::with_capacity(samples);
    let mut nodes_total = 0usize;
    let mut nodes_in_view = 0usize;
    let mut snapshot_bytes = 0usize;
    let mut update_bytes = 0usize;
    let mut compact_bytes = 0usize;
    let mut update_kind = String::new();

    for _ in 0..samples {
        let start = Instant::now();
        let mut next = mock_snapshot(scenario, nodes, 1);
        let acquisition_us = micros(start.elapsed());
        nodes_total = next.nodes.len();

        let start = Instant::now();
        prune_snapshot(&mut next, options);
        let prune_us = micros(start.elapsed());
        nodes_in_view = next.nodes.len();

        let start = Instant::now();
        let plan = plan_update(&prev, &next);
        let diff_us = micros(start.elapsed());

        let start = Instant::now();
        let applied = apply_plan(&prev, &plan)
            .map_err(|error| format!("delta application failed: {error}"))?;
        let apply_us = micros(start.elapsed());
        if applied.rev != next.rev || applied.nodes != next.nodes {
            return Err(
                "internal error: the applied update does not match the snapshot".to_string(),
            );
        }

        let start = Instant::now();
        let text = compact(&next, &CompactOptions::default());
        let compact_us = micros(start.elapsed());
        compact_bytes = text.len();

        let start = Instant::now();
        let snapshot_json = serde_json::to_vec(&next)
            .map_err(|error| format!("cannot serialize the snapshot: {error}"))?;
        let update_json = serde_json::to_vec(&plan)
            .map_err(|error| format!("cannot serialize the update: {error}"))?;
        let serialize_us = micros(start.elapsed());
        snapshot_bytes = snapshot_json.len();
        update_bytes = update_json.len();
        update_kind = match &plan {
            UpdatePlan::Full(_) => "full".to_string(),
            UpdatePlan::Delta(_) => "delta".to_string(),
        };

        acquisition.push(acquisition_us);
        pruning.push(prune_us);
        diffing.push(diff_us);
        applying.push(apply_us);
        compacting.push(compact_us);
        serializing.push(serialize_us);
        rendering.push(
            diff_us
                .saturating_add(apply_us)
                .saturating_add(compact_us)
                .saturating_add(serialize_us),
        );
        cpu.push(
            acquisition_us
                .saturating_add(prune_us)
                .saturating_add(diff_us)
                .saturating_add(apply_us)
                .saturating_add(compact_us)
                .saturating_add(serialize_us),
        );
    }

    let mut stages = BTreeMap::new();
    stages.insert("acquisition_mock".to_string(), summarize(&mut acquisition));
    stages.insert("prune".to_string(), summarize(&mut pruning));
    stages.insert("diff".to_string(), summarize(&mut diffing));
    stages.insert("apply".to_string(), summarize(&mut applying));
    stages.insert("compact".to_string(), summarize(&mut compacting));
    stages.insert("serialize".to_string(), summarize(&mut serializing));

    Ok(BenchReport {
        scenario: scenario.to_string(),
        device: device.unwrap_or("mock").to_string(),
        samples,
        synthetic_nodes: nodes,
        nodes_total,
        nodes_in_view,
        snapshot_bytes,
        update_bytes,
        compact_bytes,
        update_kind,
        cpu_us_per_sample: mean(&cpu),
        stages,
        event_to_render: summarize(&mut rendering),
        note: BENCH_NOTE.to_string(),
    })
}

fn print_bench_report(report: &BenchReport) {
    let scenario = &report.scenario;
    let device = &report.device;
    let nodes_in_view = report.nodes_in_view;
    let nodes_total = report.nodes_total;
    let synthetic_nodes = report.synthetic_nodes;
    let update_bytes = report.update_bytes;
    let update_kind = &report.update_kind;
    let snapshot_bytes = report.snapshot_bytes;
    let compact_bytes = report.compact_bytes;
    let cpu = millis(report.cpu_us_per_sample);
    let render = &report.event_to_render;
    println!("# impresario inspector bench (mock pipeline)");
    println!();
    println!("- scenario: {scenario}");
    println!("- device: {device} (synthetic; no device attached)");
    println!("- samples: {}", report.samples);
    println!(
        "- nodes: {nodes_in_view} in view / {nodes_total} total ({synthetic_nodes} synthetic)"
    );
    println!(
        "- payload: {update_bytes} bytes ({update_kind} update), {snapshot_bytes} bytes (full \
         snapshot), {compact_bytes} bytes (compact text)"
    );
    println!("- cpu (mock, single-threaded): {cpu}");
    println!(
        "- event->render (mock pipeline): p50 {}, p95 {}, p99 {}",
        millis(render.p50_us),
        millis(render.p95_us),
        millis(render.p99_us)
    );
    println!();
    println!("| stage | p50 | p95 | p99 | mean |");
    println!("|---|---:|---:|---:|---:|");
    for (name, stage) in &report.stages {
        println!(
            "| {name} | {} | {} | {} | {} |",
            millis(stage.p50_us),
            millis(stage.p95_us),
            millis(stage.p99_us),
            millis(stage.mean_us)
        );
    }
    println!();
    println!("note: {}", report.note);
}

fn summarize(values: &mut [u64]) -> BenchStage {
    values.sort_unstable();
    BenchStage {
        p50_us: percentile(values, 50),
        p95_us: percentile(values, 95),
        p99_us: percentile(values, 99),
        mean_us: mean(values),
    }
}

fn percentile(sorted: &[u64], percent: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = percent.saturating_mul(sorted.len().saturating_sub(1)) / 100;
    sorted.get(rank).copied().unwrap_or(0)
}

fn mean(values: &[u64]) -> u64 {
    if values.is_empty() {
        return 0;
    }
    let total = values.iter().copied().fold(0u64, u64::saturating_add);
    total / values.len() as u64
}

fn micros(duration: Duration) -> u64 {
    u64::try_from(duration.as_micros()).unwrap_or(u64::MAX)
}

fn millis(micros: u64) -> String {
    format!("{:.3} ms", micros as f64 / 1000.0)
}

/// Build a deterministic synthetic snapshot for the mock pipeline.
///
/// `step` 0 is the base screen; step 1 applies the scenario change:
/// scroll moves the page, navigate rewrites names and focuses a link, and
/// modal hides part of the background and adds an overlay dialog.
fn mock_snapshot(scenario: &str, nodes: usize, step: u64) -> Snapshot {
    let screen = ScreenInfo::logical(BENCH_VIEWPORT);
    let columns = BENCH_COLUMNS.max(1);
    let cell_width = BENCH_VIEWPORT.0 / columns as f32;
    let offset = if scenario == "scroll" && step > 0 {
        BENCH_VIEWPORT.1 / 2.0
    } else {
        0.0
    };
    let mut list = Vec::with_capacity(nodes.saturating_add(10));
    list.push(SnapshotNode::new(
        1,
        0,
        Role::Generic,
        "bench-app",
        Rect::new(0.0, 0.0, BENCH_VIEWPORT.0, BENCH_VIEWPORT.1),
    ));
    let roles = [
        Role::Button,
        Role::Link,
        Role::Text,
        Role::ListItem,
        Role::Image,
    ];
    for index in 0..nodes {
        let id = index as u64 + 2;
        let column = index % columns;
        let row = index / columns;
        let role = roles
            .get(index % roles.len())
            .copied()
            .unwrap_or(Role::Generic);
        let mut node = SnapshotNode::new(
            id,
            1,
            role,
            format!("Item {index}"),
            Rect::new(
                column as f32 * cell_width,
                row as f32 * BENCH_CELL_HEIGHT - offset,
                (cell_width - 2.0).max(1.0),
                BENCH_CELL_HEIGHT - 2.0,
            ),
        )
        .with_text(format!("Bench item {index}"));
        if index % 11 == 0 {
            node = node.with_test_id(format!("item-{index}"));
        }
        if scenario == "navigate" && step > 0 && index % 5 == 0 {
            node.name = format!("Item {index} updated");
            node.text = format!("Bench item {index} updated");
        }
        if scenario == "modal" && step > 0 && index % 3 == 0 {
            node.state.hidden_by_a11y = true;
        }
        list.push(node);
    }
    if scenario == "modal" && step > 0 {
        let dialog_id = nodes as u64 + 2;
        list.push(
            SnapshotNode::new(
                dialog_id,
                1,
                Role::Dialog,
                "Bench dialog",
                Rect::new(320.0, 180.0, 640.0, 360.0),
            )
            .with_escapes_clip(true),
        );
        for index in 0..8 {
            let id = dialog_id + 1 + index as u64;
            list.push(SnapshotNode::new(
                id,
                dialog_id,
                Role::Button,
                format!("Action {index}"),
                Rect::new(352.0, 220.0 + index as f32 * 36.0, 576.0, 32.0),
            ));
        }
    }
    if scenario == "scroll" && step > 0 {
        if let Some(root) = list.first_mut() {
            root.scroll = Some(ScrollInfo::vertical(true, true));
        }
    }
    if scenario == "navigate" && step > 0 {
        if let Some(node) = list.get_mut(1) {
            node.state.focusable = true;
            node.state.focused = true;
        }
    }
    Snapshot::new("bench-device", "bench-device", Platform::Web, screen, list)
        .with_rev(step.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_polls_until_push_is_active() {
        assert!(poll_on_tick(PUSH_PROBING));
        assert!(!poll_on_tick(PUSH_ACTIVE));
        assert!(poll_on_tick(PUSH_FALLBACK));
    }

    #[test]
    fn run_conflict_policy_selects_the_inspector_action() {
        assert_eq!(
            run_conflict_action(InspectorRunConflict::Readonly, None),
            RunConflictAction::Keep
        );
        assert_eq!(
            run_conflict_action(InspectorRunConflict::Readonly, Some("run-1")),
            RunConflictAction::Readonly
        );
        assert_eq!(
            run_conflict_action(InspectorRunConflict::Exclusive, None),
            RunConflictAction::Keep
        );
        assert_eq!(
            run_conflict_action(InspectorRunConflict::Exclusive, Some("run-1")),
            RunConflictAction::Detach
        );
        assert_eq!(
            run_conflict_action(InspectorRunConflict::BlockRun, Some("run-1")),
            RunConflictAction::Readonly
        );
    }

    fn layer_b_test_snapshot() -> Snapshot {
        let screen = ScreenInfo::logical((400.0, 800.0));
        let nodes = vec![
            SnapshotNode::new(
                1,
                0,
                Role::Generic,
                "root",
                Rect::new(0.0, 0.0, 400.0, 800.0),
            ),
            SnapshotNode::new(
                7,
                1,
                Role::Button,
                "Increment",
                Rect::new(100.0, 200.0, 40.0, 20.0),
            )
            .with_test_id("counter.increment"),
        ];
        Snapshot::new(
            "flutter-device",
            "flutter-device",
            Platform::Android,
            screen,
            nodes,
        )
    }

    #[test]
    fn layer_b_tap_ref_uses_the_snapshot_node_center() {
        let snapshot = layer_b_test_snapshot();
        let mut request = pb::InspectorInputRequest {
            kind: pb::InspectorInputKind::Tap as i32,
            node_id: 7,
            x: 1.0,
            y: 2.0,
            ..Default::default()
        };
        let focus =
            prepare_layer_b_input(&mut request, Some("b"), Some(&snapshot)).expect("translate");
        assert_eq!(focus, None);
        assert_eq!(request.node_id, 0);
        assert_eq!(request.x, 120.0);
        assert_eq!(request.y, 210.0);
    }

    #[test]
    fn layer_b_type_ref_returns_a_focus_tap_and_targets_the_focused_field() {
        let snapshot = layer_b_test_snapshot();
        let mut request = pb::InspectorInputRequest {
            kind: pb::InspectorInputKind::Type as i32,
            node_id: 7,
            text: "hello".to_string(),
            ..Default::default()
        };
        let focus =
            prepare_layer_b_input(&mut request, Some("b"), Some(&snapshot)).expect("translate");
        assert_eq!(focus, Some(LayerBTapPoint { x: 120.0, y: 210.0 }));
        assert_eq!(request.node_id, 0);
        assert_eq!(request.text, "hello");
    }

    #[test]
    fn layer_b_translation_leaves_layer_a_and_coordinate_inputs_alone() {
        let snapshot = layer_b_test_snapshot();
        let mut layer_a = pb::InspectorInputRequest {
            kind: pb::InspectorInputKind::Tap as i32,
            node_id: 7,
            x: 1.0,
            y: 2.0,
            ..Default::default()
        };
        assert_eq!(
            prepare_layer_b_input(&mut layer_a, Some("a"), Some(&snapshot)).expect("translate"),
            None
        );
        assert_eq!(layer_a.node_id, 7);
        assert_eq!((layer_a.x, layer_a.y), (1.0, 2.0));

        let mut coordinate = pb::InspectorInputRequest {
            kind: pb::InspectorInputKind::Tap as i32,
            x: 33.0,
            y: 44.0,
            ..Default::default()
        };
        assert_eq!(
            prepare_layer_b_input(&mut coordinate, Some("b"), Some(&snapshot)).expect("translate"),
            None
        );
        assert_eq!((coordinate.x, coordinate.y), (33.0, 44.0));
    }

    #[test]
    fn layer_b_unknown_or_unavailable_refs_are_reported() {
        let snapshot = layer_b_test_snapshot();
        let mut missing = pb::InspectorInputRequest {
            kind: pb::InspectorInputKind::Tap as i32,
            node_id: 99,
            ..Default::default()
        };
        let error = prepare_layer_b_input(&mut missing, Some("b"), Some(&snapshot))
            .expect_err("unknown ref");
        assert!(error.contains("99"), "{error}");

        let error = prepare_layer_b_input(&mut missing, Some("b"), None).expect_err("no snapshot");
        assert!(error.contains("unavailable"), "{error}");
    }

    #[test]
    fn poll_interval_is_bounded() {
        let mut config = ImpresarioConfig {
            project: "t".to_string(),
            timeout_default_ms: 1000,
            screenshot_on_failure: false,
            report_output: PathBuf::from("./reports"),
            plays_dir: PathBuf::from("./plays"),
            scenes_dir: PathBuf::from("./scenes"),
            theatres_dir: PathBuf::from("./theatres"),
            retries: 0,
            parallel_devices: 1,
            app_reset: impresario_core::config::AppReset::PerAct,
            poll_interval_ms: 100,
            scroll_max_attempts: 1,
            focus_max_steps: 1,
            agent_start_timeout_ms: 1000,
            command_grace_ms: 0,
            reporters: Vec::new(),
            unverifiable_policy: impresario_core::probe::UnverifiablePolicy::Fail,
            schedules: Vec::new(),
            watchers: Vec::new(),
            notifications: Default::default(),
            inspector: Default::default(),
        };
        assert_eq!(config.inspector.poll_interval(), Duration::from_millis(250));
        config.inspector.fps = 0;
        assert_eq!(config.inspector.poll_interval(), Duration::from_secs(1));
        config.inspector.fps = 100;
        assert_eq!(config.inspector.poll_interval(), Duration::from_millis(33));
    }

    #[test]
    fn scene_watch_reports_external_changes_once() {
        let temp = tempfile::tempdir().expect("tempdir");
        let path = temp.path().join("watched.scene");
        std::fs::write(&path, "first").expect("write scene");
        let watch = SceneWatch::default();
        watch.note(&path, Some(&revision_of_bytes(b"first")));
        assert!(watch.scan().is_empty(), "an unchanged file reports nothing");

        std::fs::write(&path, "second").expect("write scene");
        let changes = watch.scan();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path, path);
        assert_eq!(
            changes[0].previous_revision.as_deref(),
            Some(revision_of_bytes(b"first").as_str())
        );
        assert_eq!(
            changes[0].revision.as_deref(),
            Some(revision_of_bytes(b"second").as_str())
        );
        assert!(watch.scan().is_empty(), "a change is reported once");

        // An inspector write records the new baseline under the write guard;
        // the scanner then sees no external change.
        let mut guard = watch.begin_write();
        std::fs::write(&path, "third").expect("write scene");
        guard.record(&path, Some(&revision_of_bytes(b"third")));
        drop(guard);
        assert!(watch.scan().is_empty());

        std::fs::remove_file(&path).expect("remove scene");
        let changes = watch.scan();
        assert_eq!(changes.len(), 1);
        assert!(changes[0].revision.is_none(), "deletion is a change");
        assert!(watch.scan().is_empty(), "deletion is reported once");
    }

    #[test]
    fn state_file_is_json() {
        let state = StateFile {
            url: "http://127.0.0.1:7311/".to_string(),
            bind: "127.0.0.1".to_string(),
            port: 7311,
            token: None,
            device: Some("tv".to_string()),
            platform: Some("webos".to_string()),
            workspace: ".".to_string(),
            pid: 1,
            version: "0.0.0".to_string(),
            started_at: "now".to_string(),
        };
        let text = serde_json::to_string(&state).expect("state serializes");
        assert!(text.contains("\"port\":7311"));
    }

    #[test]
    fn bench_percentiles_are_monotonic() {
        let mut values: Vec<u64> = (1..=100).collect();
        let stage = summarize(&mut values);
        assert_eq!(stage.p50_us, 50);
        assert_eq!(stage.p95_us, 95);
        assert_eq!(stage.p99_us, 99);
        assert_eq!(stage.mean_us, 50);
        assert_eq!(percentile(&[], 95), 0);
        assert_eq!(mean(&[]), 0);
    }

    #[test]
    fn bench_scenarios_apply_cleanly() {
        let screen = ScreenInfo::logical(BENCH_VIEWPORT);
        let options = PruningOptions::for_screen(&screen);
        for scenario in ["scroll", "navigate", "modal"] {
            let mut prev = mock_snapshot(scenario, 300, 0);
            prune_snapshot(&mut prev, options);
            let mut next = mock_snapshot(scenario, 300, 1);
            prune_snapshot(&mut next, options);
            assert!(!next.nodes.is_empty(), "{scenario} keeps visible nodes");
            next.validate().expect("pruned snapshot is valid");
            let plan = plan_update(&prev, &next);
            let applied = apply_plan(&prev, &plan).expect("the update applies");
            assert_eq!(applied.rev, next.rev);
            assert_eq!(applied.nodes, next.nodes);
            if scenario == "modal" {
                assert!(next.nodes.iter().any(|node| node.role == Role::Dialog));
            }
            if scenario == "scroll" {
                assert!(next
                    .nodes
                    .first()
                    .and_then(|node| node.scroll)
                    .is_some_and(|scroll| scroll.can_scroll_forward));
            }
        }
    }

    #[test]
    fn bench_report_has_stable_shape() {
        let report = bench_report(3, 1200, "scroll", Some("tv")).expect("bench report");
        assert_eq!(report.device, "tv");
        assert_eq!(report.scenario, "scroll");
        assert_eq!(report.samples, 3);
        assert_eq!(report.synthetic_nodes, 1200);
        assert_eq!(report.nodes_total, 1201);
        assert!(report.nodes_in_view > 0);
        assert!(report.nodes_in_view < report.nodes_total);
        assert!(report.snapshot_bytes > 0);
        assert!(report.update_bytes > 0);
        assert!(report.compact_bytes > 0);
        assert!(matches!(report.update_kind.as_str(), "full" | "delta"));
        assert_eq!(report.stages.len(), 6);
        assert!(report.stages.contains_key("prune"));
        assert!(report.stages.contains_key("serialize"));
    }

    #[test]
    fn bench_rejects_invalid_arguments() {
        assert!(bench_report(0, 10, "scroll", None).is_err());
        assert!(bench_report(1, 0, "scroll", None).is_err());
        assert!(bench_report(1, 10, "unknown", None).is_err());
    }

    #[test]
    fn publish_revision_only_advances_on_content_change() {
        let first = mock_snapshot("scroll", 8, 0);
        assert_eq!(next_publish_rev(None, 0, 0, &first), Some(1));

        let mut same = first.clone();
        same.rev = 99;
        same.stats.acquisition_ms = 500;
        assert_eq!(next_publish_rev(Some(&first), 1, 1, &same), None);

        // Reattach resets the status revision but must not reset the master
        // revision.
        assert_eq!(next_publish_rev(Some(&first), 1, 0, &same), Some(2));

        let mut changed = same.clone();
        changed.nodes[1].name = "changed".to_string();
        assert_eq!(next_publish_rev(Some(&first), 1, 1, &changed), Some(2));
        assert_eq!(next_publish_rev(Some(&first), 7, 7, &same), None);
        assert_eq!(next_publish_rev(Some(&first), 7, 7, &changed), Some(8));

        // No previous snapshot (fresh process or after detach): full update.
        assert_eq!(next_publish_rev(None, 7, 0, &same), Some(8));
    }
}
