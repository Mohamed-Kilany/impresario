//! Native WebView DOM bridges (INS-R7).
//!
//! Android WebView exposes the Chrome DevTools Protocol on the app's
//! `@webview_devtools_remote_<pid>` abstract socket once the app calls
//! `WebView.setWebContentsDebuggingEnabled(true)`. The Android transport
//! forwards that socket to a host loopback port on demand; this module lists
//! the page, drives the connector's read-only inspector script through the
//! same CDP backend the connector uses, converts the DOM snapshot with the
//! shared converter and merges it under the native `android.webkit.WebView`
//! node as [`Context::WebView`] nodes. The native accessibility subtree inside
//! the WebView is replaced by the merged DOM subtree on success; when no
//! debuggable socket exists or the bridge fails, the native subtree is kept
//! and a `WEBVIEW_NOT_DEBUGGABLE` / `WEBVIEW_UNAVAILABLE` degraded entry is
//! recorded.
//!
//! Input targeting a merged node (or a point inside a bridged WebView) is
//! routed through the same CDP session before falling back to the native
//! agent. Camera, screenshot and system actions stay on the native path.
//!
//! Apple WKWebView nodes (XCUI element type `webView`) are detected too, but
//! no WebKit remote-inspector bridge is implemented; tvOS has no WebKit and no
//! iOS test device is available (2026-12-29), so Apple snapshots keep the
//! native accessibility subtree and record `WEBVIEW_UNAVAILABLE`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::{Duration, Instant};

use impresario_clients::transport::WebViewBridge;
use impresario_connector::backends::raw::RawCdpBackend;
use impresario_connector::exec::{ExecOptions, Executor, KeyDispatchMode};
use impresario_connector::pages::{self, HostPort};
use impresario_connector::ConnectorError;
use impresario_core::command::WireErrorCode;
use impresario_core::config::DeviceConfig;
use impresario_core::platforms::Platform;
use impresario_inspector_core::snapshot::{Degraded, DegradedReason, Snapshot, SnapshotNode};
use impresario_locator::{Context, Rect};
use impresario_proto::v1 as pb;
use serde_json::Value;

/// Mapped WebView DOM ids start above every native id range.
pub(crate) const WEBVIEW_ID_BASE: u64 = 1 << 48;
/// Space reserved per WebView slot inside the 2^53 JS-safe integer range.
pub(crate) const WEBVIEW_ID_STRIDE: u64 = 1 << 36;
/// Cap on concurrent bridged WebViews per attachment.
const MAX_WEBVIEW_SLOTS: u64 = 1_024;
/// Budget for listing pages and connecting one WebView session.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
/// Budget for one WebView DOM snapshot.
const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(3);
/// Budget for one routed WebView input action.
const INPUT_TIMEOUT: Duration = Duration::from_secs(5);
/// Retry delay after a failed bridge attempt for one package.
const RETRY_BACKOFF: Duration = Duration::from_secs(2);
/// Longest error message embedded in a degraded entry.
const MAX_MESSAGE_CHARS: usize = 512;
/// Cap on degraded entries appended by the bridge.
const MAX_DEGRADED_ENTRIES: usize = 256;

/// A native WebView node found in the platform snapshot.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct WebViewTarget {
    pub node_id: u64,
    pub package: String,
    pub bounds: Rect,
    pub visible_fraction: f32,
}

impl WebViewTarget {
    /// Stable per-poll session key: the package plus its occurrence index.
    #[must_use]
    pub(crate) fn key(&self, ordinal: usize) -> String {
        if self.package.is_empty() {
            format!("<unknown>#{ordinal}")
        } else {
            format!("{}#{ordinal}", self.package)
        }
    }
}

/// The DOM subtree to attach under one native WebView node.
#[derive(Debug)]
pub(crate) struct MergePlan {
    pub target_node_id: u64,
    pub slot: u64,
    pub dom: Snapshot,
    pub bounds: Rect,
    pub webview_visible_fraction: f32,
}

fn raw_json(node: &SnapshotNode) -> Option<Value> {
    let raw = node.raw.get("raw")?;
    serde_json::from_str(raw).ok()
}

fn is_android_webview_class(class_name: &str) -> bool {
    class_name == "android.webkit.WebView" || class_name.ends_with("WebView")
}

fn is_apple_webview(raw: &Value) -> bool {
    raw.get("type")
        .and_then(Value::as_str)
        .is_some_and(|kind| kind.eq_ignore_ascii_case("webView"))
}

/// Detect native WebView nodes for `platform`, outermost first. Nested
/// WebViews are skipped because the outer DOM subtree already owns the area;
/// zero-visible WebViews are skipped because there is no DOM viewport to map.
#[must_use]
pub(crate) fn detect_targets(
    nodes: &[SnapshotNode],
    platform: Platform,
    default_package: Option<&str>,
) -> Vec<WebViewTarget> {
    let android = matches!(platform, Platform::Android | Platform::AndroidTv);
    let apple = matches!(platform, Platform::Ios | Platform::Tvos);
    if !android && !apple {
        return Vec::new();
    }
    let mut candidates: Vec<WebViewTarget> = Vec::new();
    for node in nodes {
        if node.visible_fraction <= 0.0 {
            continue;
        }
        let Some(raw) = raw_json(node) else {
            continue;
        };
        let matches = if android {
            raw.get("class")
                .and_then(Value::as_str)
                .is_some_and(is_android_webview_class)
        } else {
            is_apple_webview(&raw)
        };
        if !matches {
            continue;
        }
        let package = if android {
            raw.get("package")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .or(default_package)
                .unwrap_or("")
                .to_string()
        } else {
            // Apple WKWebView nodes report an accessibility identifier, not
            // the owning bundle id; the session keeps the package in `raw`
            // only when the agent knows it.
            raw.get("package")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .or(default_package)
                .unwrap_or("")
                .to_string()
        };
        candidates.push(WebViewTarget {
            node_id: node.id,
            package,
            bounds: node.bounds,
            visible_fraction: node.visible_fraction,
        });
    }
    if candidates.len() <= 1 {
        return candidates;
    }
    let candidate_ids: BTreeSet<u64> = candidates.iter().map(|target| target.node_id).collect();
    let parent_by_id: BTreeMap<u64, u64> =
        nodes.iter().map(|node| (node.id, node.parent_id)).collect();
    candidates
        .into_iter()
        .filter(|target| !has_ancestor_in(target.node_id, &parent_by_id, &candidate_ids))
        .collect()
}

fn has_ancestor_in(
    node_id: u64,
    parent_by_id: &BTreeMap<u64, u64>,
    ancestors: &BTreeSet<u64>,
) -> bool {
    let mut current = node_id;
    let mut guard = 0_u32;
    while let Some(parent) = parent_by_id.get(&current).copied() {
        if parent == 0 || guard >= 256 {
            return false;
        }
        if ancestors.contains(&parent) {
            return true;
        }
        current = parent;
        guard += 1;
    }
    false
}

/// Map one DOM node id into the high WebView id namespace.
#[must_use]
pub(crate) fn mapped_id(slot: u64, dom_id: u64) -> Option<u64> {
    if dom_id == 0 || dom_id >= WEBVIEW_ID_STRIDE || slot >= MAX_WEBVIEW_SLOTS {
        return None;
    }
    Some(WEBVIEW_ID_BASE + slot * WEBVIEW_ID_STRIDE + dom_id)
}

/// Recover `(slot, dom_id)` from a mapped id.
#[must_use]
pub(crate) fn decode_mapped_id(id: u64) -> Option<(u64, u64)> {
    let offset = id.checked_sub(WEBVIEW_ID_BASE)?;
    let slot = offset / WEBVIEW_ID_STRIDE;
    let dom_id = offset % WEBVIEW_ID_STRIDE;
    if dom_id == 0 || slot >= MAX_WEBVIEW_SLOTS {
        return None;
    }
    Some((slot, dom_id))
}

fn truncate_message(message: &str) -> String {
    let mut out: String = message.chars().take(MAX_MESSAGE_CHARS).collect();
    if message.chars().count() > MAX_MESSAGE_CHARS {
        out.push('…');
    }
    out
}

fn webview_degraded(reason: DegradedReason, message: String) -> Degraded {
    Degraded {
        reason,
        message: truncate_message(&message),
        node_path: None,
        partial: false,
    }
}

/// Merge every successful DOM plan into the native snapshot.
///
/// Native descendants of a bridged WebView node are removed and replaced by
/// scaled DOM nodes parented under that node; DOM root nodes become direct
/// children of the WebView node. Returns degraded entries for DOM nodes that
/// could not be mapped.
pub(crate) fn merge_plans(native: &mut Snapshot, plans: &[MergePlan]) -> Vec<Degraded> {
    let mut degraded = Vec::new();
    if plans.is_empty() {
        return degraded;
    }
    let target_ids: BTreeSet<u64> = plans.iter().map(|plan| plan.target_node_id).collect();
    let parent_by_id: BTreeMap<u64, u64> = native
        .nodes
        .iter()
        .map(|node| (node.id, node.parent_id))
        .collect();
    let drop_ids: BTreeSet<u64> = native
        .nodes
        .iter()
        .filter(|node| {
            !target_ids.contains(&node.id) && has_ancestor_in(node.id, &parent_by_id, &target_ids)
        })
        .map(|node| node.id)
        .collect();

    let mut used_ids: BTreeSet<u64> = native
        .nodes
        .iter()
        .filter(|node| !drop_ids.contains(&node.id))
        .map(|node| node.id)
        .collect();
    let mut appended: Vec<SnapshotNode> = Vec::new();

    for plan in plans {
        let target_bounds = plan.bounds;
        let page_w = plan.dom.screen.logical_w;
        let page_h = plan.dom.screen.logical_h;
        let sx = if page_w > 0.0 && target_bounds.w > 0.0 {
            target_bounds.w / page_w
        } else {
            1.0
        };
        let sy = if page_h > 0.0 && target_bounds.h > 0.0 {
            target_bounds.h / page_h
        } else {
            1.0
        };
        let dom_ids: BTreeSet<u64> = plan.dom.nodes.iter().map(|node| node.id).collect();
        let mut plan_mapped: BTreeMap<u64, u64> = BTreeMap::new();
        for node in &plan.dom.nodes {
            let Some(id) = mapped_id(plan.slot, node.id) else {
                degraded.push(webview_degraded(
                    DegradedReason::WebviewUnavailable,
                    format!(
                        "WEBVIEW_UNAVAILABLE: DOM node {} exceeds the WebView id budget",
                        node.id
                    ),
                ));
                continue;
            };
            if used_ids.contains(&id) || plan_mapped.values().any(|existing| *existing == id) {
                degraded.push(webview_degraded(
                    DegradedReason::WebviewUnavailable,
                    format!(
                        "WEBVIEW_UNAVAILABLE: WebView DOM node {id} collides with a native node"
                    ),
                ));
                continue;
            }
            plan_mapped.insert(node.id, id);
        }
        for mapped in plan_mapped.values() {
            used_ids.insert(*mapped);
        }
        for entry in &plan.dom.degraded {
            let mut entry = entry.clone();
            entry.message = truncate_message(&format!("WebView DOM: {}", entry.message));
            degraded.push(entry);
        }
        for node in &plan.dom.nodes {
            let Some(&mapped) = plan_mapped.get(&node.id) else {
                continue;
            };
            let parent_id = if node.parent_id == 0 || !dom_ids.contains(&node.parent_id) {
                plan.target_node_id
            } else {
                plan_mapped
                    .get(&node.parent_id)
                    .copied()
                    .unwrap_or(plan.target_node_id)
            };
            let mut merged = node.clone();
            merged.id = mapped;
            merged.parent_id = parent_id;
            merged.context = Context::WebView;
            merged.bounds = Rect::new(
                target_bounds.x + node.bounds.x * sx,
                target_bounds.y + node.bounds.y * sy,
                node.bounds.w * sx,
                node.bounds.h * sy,
            );
            merged.visible_fraction =
                (node.visible_fraction * plan.webview_visible_fraction).clamp(0.0, 1.0);
            merged.source_path = if node.source_path.is_empty() {
                format!("webview:{}", plan.slot)
            } else {
                format!("webview:{}:{}", plan.slot, node.source_path)
            };
            appended.push(merged);
        }
    }

    let mut nodes: Vec<SnapshotNode> = native
        .nodes
        .drain(..)
        .filter(|node| !drop_ids.contains(&node.id))
        .collect();
    nodes.extend(appended);
    native.nodes = nodes;
    native.rebuild();
    degraded
}

/// One connected CDP WebView session.
struct ManagedSession {
    slot: u64,
    package: String,
    executor: Arc<Executor>,
    rev: AtomicU64,
    device_info: pb::DeviceInfo,
    page_w: f32,
    page_h: f32,
    bounds: Rect,
}

impl ManagedSession {
    async fn close(self) {
        self.executor.backend().close().await;
    }

    fn point_to_local(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        if self.bounds.w <= 0.0
            || self.bounds.h <= 0.0
            || self.page_w <= 0.0
            || self.page_h <= 0.0
            || x < self.bounds.x
            || y < self.bounds.y
            || x > self.bounds.x + self.bounds.w
            || y > self.bounds.y + self.bounds.h
        {
            return None;
        }
        let local_x = (x - self.bounds.x) * self.page_w / self.bounds.w;
        let local_y = (y - self.bounds.y) * self.page_h / self.bounds.h;
        Some((local_x, local_y))
    }
}

struct FailedBridge {
    retry_after: Instant,
    reason: DegradedReason,
    message: String,
}

/// Per-attachment WebView bridge manager shared by the poll loop and input.
pub(crate) struct WebViewManager {
    platform: Platform,
    bridge: Option<Arc<dyn WebViewBridge>>,
    default_package: Option<String>,
    min_visible_fraction: f32,
    sessions: HashMap<String, ManagedSession>,
    failed: HashMap<String, FailedBridge>,
}

impl WebViewManager {
    #[must_use]
    pub(crate) fn new(
        platform: Platform,
        bridge: Option<Arc<dyn WebViewBridge>>,
        default_package: Option<String>,
        min_visible_fraction: f32,
    ) -> Self {
        Self {
            platform,
            bridge,
            default_package,
            min_visible_fraction,
            sessions: HashMap::new(),
            failed: HashMap::new(),
        }
    }

    fn android(&self) -> bool {
        matches!(self.platform, Platform::Android | Platform::AndroidTv)
    }

    fn apple(&self) -> bool {
        matches!(self.platform, Platform::Ios | Platform::Tvos)
    }

    fn next_slot(&self) -> Option<u64> {
        let used: BTreeSet<u64> = self.sessions.values().map(|session| session.slot).collect();
        (0..MAX_WEBVIEW_SLOTS).find(|slot| !used.contains(slot))
    }

    fn record_failure(&mut self, key: &str, reason: DegradedReason, message: String) {
        self.failed.insert(
            key.to_string(),
            FailedBridge {
                retry_after: Instant::now() + RETRY_BACKOFF,
                reason,
                message,
            },
        );
    }

    async fn connect_session(
        &self,
        package: &str,
        slot: u64,
        device: &DeviceConfig,
    ) -> Result<ManagedSession, (DegradedReason, String)> {
        let Some(bridge) = self.bridge.as_ref() else {
            return Err((
                DegradedReason::WebviewUnavailable,
                format!(
                    "WEBVIEW_UNAVAILABLE: no host WebView bridge is available for package \
                     '{package}' on {}",
                    self.platform
                ),
            ));
        };
        let endpoint = match bridge.prepare(package).await {
            Ok(Some(endpoint)) => endpoint,
            Ok(None) => {
                return Err((
                    DegradedReason::WebviewNotDebuggable,
                    format!(
                        "WEBVIEW_NOT_DEBUGGABLE: no WebView DevTools socket for package \
                         '{package}' (the app must call \
                         WebView.setWebContentsDebuggingEnabled(true))"
                    ),
                ))
            }
            Err(error) => {
                return Err((
                    DegradedReason::WebviewUnavailable,
                    format!(
                        "WEBVIEW_UNAVAILABLE: cannot discover a WebView DevTools socket for \
                         package '{package}': {error}"
                    ),
                ))
            }
        };
        let host_port = HostPort::parse(&endpoint).map_err(|error| {
            (
                DegradedReason::WebviewUnavailable,
                format!(
                    "WEBVIEW_UNAVAILABLE: WebView endpoint '{endpoint}' is invalid: {}",
                    error.message
                ),
            )
        })?;
        let backend = tokio::time::timeout(CONNECT_TIMEOUT, async {
            let pages = pages::list_pages(&host_port)
                .await
                .map_err(|error| error.message)?;
            let page = pages::select_page(&pages, None).map_err(|error| error.message)?;
            let ws_url = pages::page_ws_url(&page).map_err(|error| error.message)?;
            let ws_url = pages::rewrite_ws_host(&ws_url, &host_port);
            RawCdpBackend::connect(&ws_url)
                .await
                .map_err(|error| error.message)
        })
        .await
        .map_err(|_| {
            (
                DegradedReason::WebviewUnavailable,
                format!(
                    "WEBVIEW_UNAVAILABLE: connecting to the WebView DevTools socket at \
                     {endpoint} timed out"
                ),
            )
        })?
        .map_err(|message| {
            (
                DegradedReason::WebviewUnavailable,
                format!(
                    "WEBVIEW_UNAVAILABLE: WebView DevTools bridge at {endpoint} failed: {message}"
                ),
            )
        })?;
        let backend: Arc<dyn impresario_connector::backends::CdpBackend> = Arc::new(backend);
        let options = ExecOptions {
            poll_interval: Duration::from_millis(100),
            scroll_max_attempts: 10,
            focus_max_steps: 50,
            key_dispatch: KeyDispatchMode::Cdp,
            app_url: None,
        };
        let executor = Arc::new(Executor::new(self.platform, backend, options));
        let device_info = pb::DeviceInfo {
            model: device.name.clone(),
            os_name: String::new(),
            os_version: String::new(),
            screen_width_px: 0,
            screen_height_px: 0,
            pixel_ratio: 1.0,
            runtime: "WebView DevTools".to_string(),
        };
        Ok(ManagedSession {
            slot,
            package: package.to_string(),
            executor,
            rev: AtomicU64::new(0),
            device_info,
            page_w: 0.0,
            page_h: 0.0,
            bounds: Rect::new(0.0, 0.0, 0.0, 0.0),
        })
    }

    async fn fetch_dom(
        &self,
        session: &ManagedSession,
        device: &DeviceConfig,
    ) -> Result<Snapshot, String> {
        let request = pb::InspectorSnapshotRequest {
            include_system_ui: false,
            min_visible_fraction: self.min_visible_fraction,
            max_nodes: 0,
            max_depth: 0,
            include_raw: false,
            include_screenshot: false,
            screenshot_only: false,
            screenshot_scale: 0,
            include_widgets: false,
            app_ids: Vec::new(),
        };
        let response = tokio::time::timeout(
            SNAPSHOT_TIMEOUT,
            impresario_connector::inspector::snapshot(
                &session.executor,
                self.platform,
                &session.device_info,
                &session.rev,
                &request,
            ),
        )
        .await
        .map_err(|_| "the WebView DOM snapshot timed out".to_string())?
        .map_err(|error| error.message)?;
        Ok(crate::inspector::convert::snapshot_from_proto(
            &response, device,
        ))
    }

    /// Augment one native snapshot with bridged WebView DOM subtrees.
    pub(crate) async fn augment(&mut self, native: &mut Snapshot, device: &DeviceConfig) {
        let targets = detect_targets(
            &native.nodes,
            self.platform,
            self.default_package.as_deref(),
        );
        if targets.is_empty() {
            self.close_all().await;
            self.failed.clear();
            return;
        }
        let mut occurrences: HashMap<String, usize> = HashMap::new();
        let mut keyed: Vec<(String, WebViewTarget)> = Vec::new();
        for target in targets {
            let ordinal = occurrences.entry(target.package.clone()).or_insert(0);
            let key = target.key(*ordinal);
            *ordinal += 1;
            keyed.push((key, target));
        }
        let current_keys: BTreeSet<String> = keyed.iter().map(|(key, _)| key.clone()).collect();
        let stale: Vec<String> = self
            .sessions
            .keys()
            .filter(|key| !current_keys.contains(*key))
            .cloned()
            .collect();
        for key in stale {
            if let Some(session) = self.sessions.remove(&key) {
                let package = session.package.clone();
                session.close().await;
                let still_used = self
                    .sessions
                    .values()
                    .any(|session| session.package == package);
                if !still_used {
                    if let Some(bridge) = self.bridge.as_ref() {
                        bridge.release(&package);
                    }
                }
            }
        }
        self.failed.retain(|key, _| current_keys.contains(key));

        let mut plans: Vec<MergePlan> = Vec::new();
        let mut degraded: Vec<Degraded> = Vec::new();
        for (key, target) in keyed {
            if self.apple() {
                let detail = if self.platform == Platform::Tvos {
                    "Apple tvOS has no WKWebView/WebKit; the native accessibility subtree is shown"
                } else {
                    "the Apple WKWebView remote-inspector bridge is not implemented; the native \
                     accessibility subtree is shown"
                };
                degraded.push(webview_degraded(
                    DegradedReason::WebviewUnavailable,
                    format!("WEBVIEW_UNAVAILABLE: {detail}"),
                ));
                continue;
            }
            if !self.android() {
                continue;
            }
            if target.package.is_empty() {
                degraded.push(webview_degraded(
                    DegradedReason::WebviewUnavailable,
                    "WEBVIEW_UNAVAILABLE: the WebView node did not report an Android package"
                        .to_string(),
                ));
                continue;
            }
            let existing = self.sessions.remove(&key);
            if existing.is_none() {
                if let Some(failed) = self.failed.get(&key) {
                    if Instant::now() < failed.retry_after {
                        degraded.push(webview_degraded(failed.reason, failed.message.clone()));
                        continue;
                    }
                }
            }
            let slot = match existing.as_ref() {
                Some(session) => session.slot,
                None => match self.next_slot() {
                    Some(slot) => slot,
                    None => {
                        degraded.push(webview_degraded(
                            DegradedReason::WebviewUnavailable,
                            format!(
                                "WEBVIEW_UNAVAILABLE: more than {MAX_WEBVIEW_SLOTS} WebViews are active"
                            ),
                        ));
                        continue;
                    }
                },
            };
            let mut session = match existing {
                Some(session) => session,
                None => match self.connect_session(&target.package, slot, device).await {
                    Ok(session) => session,
                    Err((reason, message)) => {
                        self.record_failure(&key, reason, message.clone());
                        degraded.push(webview_degraded(reason, message));
                        continue;
                    }
                },
            };
            session.bounds = target.bounds;
            match self.fetch_dom(&session, device).await {
                Ok(dom) => {
                    self.failed.remove(&key);
                    session.page_w = dom.screen.logical_w;
                    session.page_h = dom.screen.logical_h;
                    plans.push(MergePlan {
                        target_node_id: target.node_id,
                        slot,
                        dom,
                        bounds: target.bounds,
                        webview_visible_fraction: target.visible_fraction.clamp(0.0, 1.0),
                    });
                    self.sessions.insert(key, session);
                }
                Err(error) => {
                    session.close().await;
                    let message = format!(
                        "WEBVIEW_UNAVAILABLE: WebView DOM snapshot for package '{}' failed: {error}",
                        target.package
                    );
                    self.record_failure(&key, DegradedReason::WebviewUnavailable, message.clone());
                    degraded.push(webview_degraded(
                        DegradedReason::WebviewUnavailable,
                        message,
                    ));
                }
            }
        }
        degraded.extend(merge_plans(native, &plans));
        if degraded.len() > MAX_DEGRADED_ENTRIES {
            degraded.truncate(MAX_DEGRADED_ENTRIES);
        }
        native.degraded.extend(degraded);
    }

    /// Route an input action to a bridged WebView when the target node id or
    /// point belongs to one. Returns `None` for native input; mapped node
    /// refs for key/keyboard actions clear `node_id` and stay native.
    pub(crate) async fn route_input(
        &self,
        request: &mut pb::InspectorInputRequest,
        snapshot: Option<&Snapshot>,
    ) -> Option<pb::InspectorInputResponse> {
        let kind = pb::InspectorInputKind::try_from(request.kind).ok()?;
        let mut translated = request.clone();
        let slot = if request.node_id != 0 {
            let (slot, dom_id) = decode_mapped_id(request.node_id)?;
            if !self.sessions.values().any(|session| session.slot == slot) {
                return Some(webview_input_error(
                    &ConnectorError::element_not_found(
                        "the WebView node is no longer attached; wait for the next snapshot",
                    ),
                    0,
                ));
            }
            match kind {
                pb::InspectorInputKind::Tap
                | pb::InspectorInputKind::Scroll
                | pb::InspectorInputKind::Type => {
                    translated.node_id = dom_id;
                    slot
                }
                pb::InspectorInputKind::Swipe => {
                    // Swipe carries coordinates; clear the DOM ref and fall
                    // through to the coordinate path.
                    request.node_id = 0;
                    translated.node_id = 0;
                    self.coordinate_slot(&mut translated, kind)?
                }
                _ => {
                    // Key and Keyboard stay on the native agent (D-pad/Back/IME).
                    request.node_id = 0;
                    return None;
                }
            }
        } else {
            match kind {
                pb::InspectorInputKind::Tap => self.coordinate_slot(&mut translated, kind)?,
                pb::InspectorInputKind::Swipe => self.coordinate_slot(&mut translated, kind)?,
                pb::InspectorInputKind::Type => {
                    let focused = snapshot.and_then(focused_webview_node)?;
                    let (slot, dom_id) = decode_mapped_id(focused)?;
                    translated.node_id = dom_id;
                    slot
                }
                _ => return None,
            }
        };
        let session = self
            .sessions
            .values()
            .find(|session| session.slot == slot)?;
        let response = tokio::time::timeout(
            INPUT_TIMEOUT,
            impresario_connector::inspector::input(
                &session.executor,
                self.platform,
                &session.device_info,
                &session.rev,
                &translated,
            ),
        )
        .await;
        match response {
            Ok(Ok(response)) => Some(pb::InspectorInputResponse {
                ok: response.ok,
                error: response.error,
                rev: response.rev,
            }),
            Ok(Err(error)) => Some(webview_input_error(&error, 0)),
            Err(_) => Some(webview_input_error(
                &ConnectorError::new(WireErrorCode::Timeout, "the WebView input action timed out"),
                0,
            )),
        }
    }

    /// Rewrite `request` coordinates to WebView-local coordinates when the
    /// input point is inside a bridged WebView. Returns the owning slot.
    fn coordinate_slot(
        &self,
        request: &mut pb::InspectorInputRequest,
        kind: pb::InspectorInputKind,
    ) -> Option<u64> {
        for session in self.sessions.values() {
            let Some((local_x, local_y)) = session.point_to_local(request.x, request.y) else {
                continue;
            };
            if kind == pb::InspectorInputKind::Swipe {
                let Some((end_x, end_y)) = session.point_to_local(request.end_x, request.end_y)
                else {
                    continue;
                };
                request.end_x = end_x;
                request.end_y = end_y;
            }
            request.x = local_x;
            request.y = local_y;
            return Some(session.slot);
        }
        None
    }

    pub(crate) async fn clear(&mut self) {
        self.close_all().await;
        self.failed.clear();
    }

    /// Close every CDP session and release the transport's forwards.
    pub(crate) async fn shutdown(&mut self) {
        self.close_all().await;
        self.failed.clear();
        if let Some(bridge) = self.bridge.as_ref() {
            bridge.release_all();
        }
    }

    async fn close_all(&mut self) {
        let sessions: Vec<ManagedSession> =
            self.sessions.drain().map(|(_, session)| session).collect();
        for session in sessions {
            session.close().await;
        }
    }
}

fn webview_input_error(error: &ConnectorError, rev: u64) -> pb::InspectorInputResponse {
    pb::InspectorInputResponse {
        ok: false,
        error: Some(error.to_proto()),
        rev,
    }
}

/// A focused WebView DOM node in the current snapshot, used to decide whether
/// a ref-less type action should target the WebView.
#[must_use]
pub(crate) fn focused_webview_node(snapshot: &Snapshot) -> Option<u64> {
    snapshot
        .nodes
        .iter()
        .find(|node| {
            node.state.focused
                && node.context == Context::WebView
                && decode_mapped_id(node.id).is_some()
        })
        .map(|node| node.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use impresario_connector::backends::{
        BackendError, BindingEvent, CdpBackend, ConsoleEvent, KeyEvent, MouseEvent,
    };
    use impresario_inspector_core::snapshot::{ScreenInfo, SnapshotStats};
    use impresario_locator::Role;
    use std::pin::Pin;

    struct StubBackend;

    #[async_trait::async_trait]
    impl CdpBackend for StubBackend {
        async fn evaluate(&self, _expression: &str) -> Result<Value, BackendError> {
            Ok(Value::Null)
        }

        async fn dispatch_key(&self, _event: &KeyEvent) -> Result<(), BackendError> {
            Ok(())
        }

        async fn dispatch_mouse(&self, _event: &MouseEvent) -> Result<(), BackendError> {
            Ok(())
        }

        async fn insert_text(&self, _text: &str) -> Result<(), BackendError> {
            Ok(())
        }

        async fn screenshot(&self) -> Result<Vec<u8>, BackendError> {
            Ok(Vec::new())
        }

        async fn navigate(&self, _url: &str) -> Result<(), BackendError> {
            Ok(())
        }

        async fn reload(&self) -> Result<(), BackendError> {
            Ok(())
        }

        fn console_events(&self) -> Pin<Box<dyn futures::Stream<Item = ConsoleEvent> + Send>> {
            Box::pin(futures::stream::empty())
        }

        fn binding_events(&self) -> Pin<Box<dyn futures::Stream<Item = BindingEvent> + Send>> {
            Box::pin(futures::stream::empty())
        }

        async fn close(&self) {}
    }

    fn native_snapshot(nodes: Vec<SnapshotNode>) -> Snapshot {
        Snapshot::new(
            "device",
            "Device",
            Platform::AndroidTv,
            ScreenInfo::logical((1000.0, 600.0)),
            nodes,
        )
    }

    fn native_node(
        id: u64,
        parent: u64,
        role: Role,
        bounds: Rect,
        raw: Option<&str>,
    ) -> SnapshotNode {
        let mut node = SnapshotNode::new(id, parent, role, format!("Native {id}"), bounds);
        if let Some(raw) = raw {
            node.raw.insert("raw".to_string(), raw.to_string());
        }
        node
    }

    #[test]
    fn detects_android_webview_nodes_and_package() {
        let nodes = vec![
            native_node(
                1,
                0,
                Role::Generic,
                Rect::new(0.0, 0.0, 1000.0, 600.0),
                None,
            ),
            native_node(
                2,
                1,
                Role::Generic,
                Rect::new(10.0, 20.0, 300.0, 200.0),
                Some(
                    r#"{"class":"android.webkit.WebView","package":"com.impresario.stub","framework":"native"}"#,
                ),
            ),
            native_node(
                3,
                2,
                Role::Generic,
                Rect::new(0.0, 0.0, 10.0, 10.0),
                Some(r#"{"class":"android.view.View","package":"com.impresario.stub"}"#),
            ),
        ];
        let targets = detect_targets(&nodes, Platform::AndroidTv, None);
        assert_eq!(targets.len(), 1);
        let target = targets.first().expect("target");
        assert_eq!(target.node_id, 2);
        assert_eq!(target.package, "com.impresario.stub");
        assert_eq!(target.bounds, Rect::new(10.0, 20.0, 300.0, 200.0));
    }

    #[test]
    fn detects_apple_webview_by_raw_type() {
        let nodes = vec![native_node(
            7,
            0,
            Role::Generic,
            Rect::new(0.0, 0.0, 100.0, 100.0),
            Some(r#"{"type":"webView","identifier":"page"}"#),
        )];
        let targets = detect_targets(&nodes, Platform::Tvos, Some("com.example.app"));
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].package, "com.example.app");
    }

    #[test]
    fn nested_webviews_only_bridge_the_outer_one() {
        let nodes = vec![
            native_node(
                1,
                0,
                Role::Generic,
                Rect::new(0.0, 0.0, 500.0, 500.0),
                Some(r#"{"class":"android.webkit.WebView","package":"com.app"}"#),
            ),
            native_node(
                2,
                1,
                Role::Generic,
                Rect::new(0.0, 0.0, 100.0, 100.0),
                Some(r#"{"class":"android.webkit.WebView","package":"com.app"}"#),
            ),
        ];
        let targets = detect_targets(&nodes, Platform::Android, None);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].node_id, 1);
    }

    #[test]
    fn mapped_ids_round_trip_and_stay_in_the_js_safe_range() {
        let id = mapped_id(0, 42).expect("slot 0");
        assert_eq!(decode_mapped_id(id), Some((0, 42)));
        let second = mapped_id(1, 42).expect("slot 1");
        assert_eq!(decode_mapped_id(second), Some((1, 42)));
        assert_ne!(id, second);
        assert!(second < (1_u64 << 53));
        assert_eq!(decode_mapped_id(42), None);
        assert_eq!(mapped_id(0, 0), None);
        assert_eq!(mapped_id(MAX_WEBVIEW_SLOTS, 1), None);
    }

    #[test]
    fn merge_replaces_native_descendants_and_scales_geometry() {
        let mut native = native_snapshot(vec![
            native_node(
                1,
                0,
                Role::Generic,
                Rect::new(0.0, 0.0, 1000.0, 600.0),
                None,
            ),
            native_node(
                5,
                1,
                Role::Generic,
                Rect::new(100.0, 50.0, 400.0, 300.0),
                Some(r#"{"class":"android.webkit.WebView","package":"com.app"}"#),
            ),
            native_node(6, 5, Role::Text, Rect::new(110.0, 60.0, 100.0, 20.0), None),
        ]);
        let dom_nodes = vec![
            SnapshotNode::new(
                1,
                0,
                Role::Generic,
                "doc",
                Rect::new(0.0, 0.0, 200.0, 150.0),
            )
            .with_context(Context::Web),
            SnapshotNode::new(
                2,
                1,
                Role::Button,
                "Submit",
                Rect::new(50.0, 30.0, 100.0, 40.0),
            )
            .with_context(Context::Web)
            .with_test_id("submit"),
        ];
        let dom = Snapshot::new(
            "device",
            "Device",
            Platform::Android,
            ScreenInfo::logical((200.0, 150.0)),
            dom_nodes,
        );
        let plan = MergePlan {
            target_node_id: 5,
            slot: 2,
            dom,
            bounds: Rect::new(100.0, 50.0, 400.0, 300.0),
            webview_visible_fraction: 0.5,
        };
        let degraded = merge_plans(&mut native, &[plan]);
        assert!(degraded.is_empty());
        assert!(
            native.find(6).is_none(),
            "native WebView descendants are replaced"
        );
        let root_id = mapped_id(2, 1).expect("root id");
        let button_id = mapped_id(2, 2).expect("button id");
        let root = native.find(root_id).expect("DOM root");
        assert_eq!(root.parent_id, 5);
        assert_eq!(root.context, Context::WebView);
        assert_eq!(root.bounds, Rect::new(100.0, 50.0, 400.0, 300.0));
        assert_eq!(root.visible_fraction, 0.5);
        let button = native.find(button_id).expect("DOM button");
        assert_eq!(button.parent_id, root_id);
        assert_eq!(button.test_id.as_deref(), Some("submit"));
        assert_eq!(button.bounds, Rect::new(200.0, 110.0, 200.0, 80.0));
        assert!(native.validate().is_ok());
        assert_eq!(native.children_of(5).len(), 1);
    }

    #[test]
    fn merge_reports_id_collisions_without_dropping_native_nodes() {
        let mut native = native_snapshot(vec![
            native_node(
                1,
                0,
                Role::Generic,
                Rect::new(0.0, 0.0, 1000.0, 600.0),
                None,
            ),
            native_node(
                5,
                1,
                Role::Generic,
                Rect::new(0.0, 0.0, 400.0, 300.0),
                Some(r#"{"class":"android.webkit.WebView","package":"com.app"}"#),
            ),
        ]);
        let dom = Snapshot::new(
            "device",
            "Device",
            Platform::Android,
            ScreenInfo::logical((100.0, 100.0)),
            vec![SnapshotNode::new(
                1,
                0,
                Role::Generic,
                "doc",
                Rect::new(0.0, 0.0, 100.0, 100.0),
            )],
        );
        let plan = MergePlan {
            target_node_id: 5,
            slot: MAX_WEBVIEW_SLOTS,
            dom,
            bounds: Rect::new(0.0, 0.0, 400.0, 300.0),
            webview_visible_fraction: 1.0,
        };
        let degraded = merge_plans(&mut native, &[plan]);
        assert_eq!(degraded.len(), 1);
        assert_eq!(degraded[0].reason, DegradedReason::WebviewUnavailable);
        assert!(native.find(5).is_some());
        assert!(native.validate().is_ok());
    }

    #[test]
    fn point_translation_maps_into_the_webview_viewport() {
        let session = ManagedSession {
            slot: 0,
            package: "com.app".to_string(),
            executor: Arc::new(Executor::new(
                Platform::Android,
                Arc::new(StubBackend),
                ExecOptions::default(),
            )),
            rev: AtomicU64::new(0),
            device_info: pb::DeviceInfo::default(),
            page_w: 200.0,
            page_h: 100.0,
            bounds: Rect::new(100.0, 50.0, 400.0, 200.0),
        };
        let (x, y) = session.point_to_local(200.0, 150.0).expect("inside");
        assert!((x - 50.0).abs() < 0.001);
        assert!((y - 50.0).abs() < 0.001);
        assert_eq!(session.point_to_local(99.0, 100.0), None);
        assert_eq!(session.point_to_local(600.0, 100.0), None);
    }

    #[test]
    fn focused_webview_node_ignores_native_focus() {
        let nodes = vec![
            SnapshotNode::new(
                2,
                1,
                Role::Button,
                "native",
                Rect::new(0.0, 0.0, 10.0, 10.0),
            )
            .with_context(Context::Native),
            SnapshotNode::new(
                mapped_id(1, 9).expect("mapped"),
                1,
                Role::Button,
                "web",
                Rect::new(0.0, 0.0, 10.0, 10.0),
            )
            .with_context(Context::WebView),
        ];
        let mut snapshot = native_snapshot(vec![SnapshotNode::new(
            1,
            0,
            Role::Generic,
            "root",
            Rect::new(0.0, 0.0, 100.0, 100.0),
        )]);
        for mut node in nodes {
            if node.context == Context::WebView {
                node.state.focused = true;
            }
            snapshot.nodes.push(node);
        }
        snapshot.rebuild();
        assert_eq!(focused_webview_node(&snapshot), mapped_id(1, 9));
        assert_eq!(snapshot.stats.node_count, snapshot.nodes.len());
        let _ = SnapshotStats::default();
    }
}
