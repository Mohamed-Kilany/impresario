'use strict';

/*
 * Impresario Inspector SPA.
 *
 * The server owns acquisition, pruning, locator resolution and scene edits.
 * This client renders the latest normalized snapshot, applies SSE deltas,
 * maps pointer coordinates back to nodes, and calls the JSON API. No user text
 * is ever assigned through innerHTML.
 *
 * Freeze is deliberately client-side (TASK-INSPECTOR 10.4): the server keeps
 * acquiring, while this page stops applying live snapshot/delta events so a
 * transient state can be inspected. Unfreeze fetches one full snapshot.
 */

const TOKEN = new URLSearchParams(window.location.search).get('token') || '';
const ROW_HEIGHT = 26;
const FILTER_DEBOUNCE_MS = 180;
const THEME_KEY = 'impresario.inspector.theme';
const PANEL_KEY = 'impresario.inspector.panel';
const DETAILS_TAB_KEY = 'impresario.inspector.details-tab';

const FALLBACK_KEYS = [
  'ok', 'enter', 'back', 'up', 'down', 'left', 'right', 'home', 'menu',
  'play', 'pause', 'playpause', 'rewind', 'fastforward', 'backspace',
  'volumeup', 'volumedown', 'mute', 'channelup', 'channeldown', 'stop',
  'record', 'info', 'guide', 'exit', 'subtitle', 'audio', 'search',
  'settings', 'red', 'green', 'yellow', 'blue',
  'num0', 'num1', 'num2', 'num3', 'num4', 'num5', 'num6', 'num7', 'num8', 'num9',
];

const state = {
  meta: null,
  status: null,
  snapshot: null,
  nodeIndex: new Map(),
  pollMs: 250,
  frozen: false,
  freezeInitialized: false,
  eventsOk: false,
  events: null,
  selectedId: 0,
  selectedFingerprint: null,
  selectedNode: null,
  selectionStale: false,
  selectionOffscreen: false,
  detailsFor: 0,
  detailsKey: '',
  detailsSeq: 0,
  detailsStale: false,
  suggestions: [],
  hoverId: 0,
  matchIds: new Set(),
  matchSource: '',
  locatorFilter: null,
  collapsed: new Set(),
  filter: '',
  filterTimer: 0,
  filterSeq: 0,
  rows: [],
  pendingRevealId: 0,
  scene: null,
  sceneList: [],
  sceneStale: null,
  renamingRow: null,
  verification: null,
  edit: null,
  pendingOp: null,
  composer: {
    rowMode: 'new',
    row: '',
    rowTouched: false,
    column: '',
    columnTouched: false,
    locator: '',
    locatorTouched: false,
    locatorInfo: null,
    locatorSeq: 0,
    locatorTimer: 0,
    selectionId: 0,
    selectionKey: '',
    selectionLabel: '',
    existingFilter: '',
    platform: 'android',
    platformTouched: false,
    message: '',
    messageTone: '',
    prompt: null,
    busy: false,
    lastOp: null,
    requestSeq: 0,
  },
  hasFrame: false,
  frameNote: '',
  frameTone: '',
  visualMode: false,
  visualAuto: false,
  visualRect: null,
  visualLocator: '',
  screenshotBusy: false,
  screenshotTimer: 0,
  screenshotFailures: 0,
  toastTimer: 0,
  hoverFrame: 0,
  drag: null,
  wheelAt: 0,
  statusTimer: 0,
  devices: [],
  ui: {
    panel: 'elements',
    detailsTab: 'overview',
    paletteOpen: false,
    paletteIndex: 0,
    paletteItems: [],
    paletteReturnFocus: null,
    shortcutsOpen: false,
    shortcutsReturnFocus: null,
  },
};

function byId(id) {
  return document.getElementById(id);
}

function clear(element) {
  if (!element) return;
  while (element.firstChild) element.removeChild(element.firstChild);
}

function authHeaders() {
  return TOKEN ? { Authorization: 'Bearer ' + TOKEN } : {};
}

class ApiError extends Error {
  constructor(error) {
    super((error && error.message) || 'The inspector rejected the request.');
    this.name = 'ApiError';
    this.code = (error && error.code) || 'ERROR';
    this.details = (error && error.details) || null;
  }
}

async function api(path, options) {
  const settings = options || {};
  const headers = Object.assign({}, authHeaders(), settings.headers || {});
  const request = {
    method: settings.method || (settings.body !== undefined ? 'POST' : 'GET'),
    headers,
  };
  if (settings.body !== undefined) {
    headers['Content-Type'] = 'application/json';
    request.body = JSON.stringify(settings.body);
  }
  let response;
  try {
    response = await fetch(path, request);
  } catch (error) {
    throw new ApiError({
      code: 'INSPECTOR_UNREACHABLE',
      message: 'Cannot reach the inspector: ' + error.message,
    });
  }
  let payload;
  try {
    payload = await response.json();
  } catch (error) {
    throw new ApiError({
      code: 'BAD_RESPONSE',
      message: 'The inspector returned a non-JSON response (HTTP ' + response.status + ').',
    });
  }
  if (!payload || payload.ok !== true) {
    throw new ApiError((payload && payload.error) || {
      code: 'HTTP_' + response.status,
      message: 'Request failed with HTTP ' + response.status + '.',
    });
  }
  return payload.data;
}

function toast(message, isError) {
  const element = byId('toast');
  element.textContent = message;
  element.classList.toggle('error', Boolean(isError));
  element.hidden = false;
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => {
    element.hidden = true;
  }, isError ? 8000 : 4000);
}

function makeButton(label, onClick, className) {
  const button = document.createElement('button');
  button.type = 'button';
  button.textContent = label;
  if (className) button.className = className;
  button.addEventListener('click', onClick);
  return button;
}

async function copyText(text, label) {
  const value = String(text === undefined || text === null ? '' : text);
  if (!value) return;
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(value);
    } else {
      const area = document.createElement('textarea');
      area.value = value;
      area.setAttribute('readonly', '');
      area.style.position = 'fixed';
      area.style.left = '-9999px';
      document.body.appendChild(area);
      area.select();
      document.execCommand('copy');
      document.body.removeChild(area);
    }
    toast((label || 'Value') + ' copied.');
  } catch (error) {
    toast('Could not copy: ' + error.message, true);
  }
}

function setInputStatus(text, isError) {
  const element = byId('input-status');
  element.textContent = text || '';
  element.classList.toggle('error', Boolean(isError));
}

// ---------------------------------------------------------------------------
// Status and devices
// ---------------------------------------------------------------------------

function applyStatus(status) {
  const wasAttached = Boolean(state.status && state.status.attached);
  state.status = status || null;
  if (wasAttached && !(status && status.attached)) clearSnapshot();
  renderStatus();
  if (!wasAttached && status && status.attached) scheduleScreenshot();
}

function degradedEntry(reason) {
  const entries = state.snapshot && Array.isArray(state.snapshot.degraded)
    ? state.snapshot.degraded
    : [];
  return entries.find((entry) => entry && entry.reason === reason) || null;
}

// ---------------------------------------------------------------------------
// Visual fallback (TASK-INSPECTOR 13.5)
// ---------------------------------------------------------------------------

function visualTreeUnavailable() {
  const snapshot = state.snapshot;
  if (!snapshot) return false;
  if (degradedEntry('NOT_INSPECTABLE') || degradedEntry('FLUTTER_SEMANTICS_OFF')) {
    return true;
  }
  const nodes = Array.isArray(snapshot.nodes) ? snapshot.nodes : [];
  return !nodes.some((node) => node && node.visible_fraction > 0 &&
    !(node.state && node.state.hidden_by_a11y));
}

function syncVisualFallback() {
  if (!state.snapshot) return;
  const unavailable = visualTreeUnavailable();
  if (unavailable && !state.visualAuto && !state.visualMode) {
    state.visualAuto = true;
    setVisualMode(true, { silent: true });
  } else if (!unavailable && state.visualAuto) {
    state.visualAuto = false;
    setVisualMode(false, { silent: true });
  }
}

function setVisualMode(enabled, options) {
  const next = Boolean(enabled);
  const changed = state.visualMode !== next;
  state.visualMode = next;
  if (!next) state.visualRect = null;
  const toggle = byId('region-toggle');
  if (toggle) {
    toggle.classList.toggle('active', next);
    toggle.setAttribute('aria-pressed', next ? 'true' : 'false');
  }
  const stage = byId('stage');
  if (stage) stage.classList.toggle('region-select', next);
  updateVisualBanner();
  drawOverlay();
  if (changed && !(options && options.silent)) {
    toast(next
      ? 'Region select on: drag on the screenshot to create a fragile region= locator.'
      : 'Region select off: dragging on the screenshot scrolls the device again.');
  }
}

function updateVisualBanner() {
  const banner = byId('visual-banner');
  if (!banner) return;
  const unavailable = visualTreeUnavailable();
  const attached = Boolean(state.status && state.status.attached);
  const parts = [];
  if (attached && state.visualMode) {
    parts.push(unavailable
      ? 'Visual fallback: no addressable tree is available. Drag on the screenshot to create a fragile region= locator.'
      : 'Region select: drag on the screenshot to create a fragile region= locator. Prefer a tree-based locator when one exists.');
  } else if (attached && unavailable) {
    parts.push('No addressable tree is available. Turn on Region and drag on the screenshot to create a fragile region= locator.');
  }
  if (attached && (unavailable || state.visualMode) && state.frameTone) {
    parts.push((state.frameTone === 'black' ? 'The frame is black' : 'The frame is nearly uniform') +
      '. Protected DRM video, a canvas/game surface, or a screen that is still loading can look like this; ' +
      'region selection still works, and playback/DRM checks belong to TASK-3.');
  }
  if (attached && state.visualLocator) {
    parts.push('Current region: ' + state.visualLocator + ' (fragile).');
  }
  if (!parts.length) {
    banner.hidden = true;
    banner.textContent = '';
    return;
  }
  banner.hidden = false;
  banner.textContent = parts.join(' ');
}

function frameToneOf(image) {
  try {
    if (!image.naturalWidth || !image.naturalHeight) return '';
    const canvas = document.createElement('canvas');
    canvas.width = 32;
    canvas.height = Math.max(1, Math.round(32 * image.naturalHeight / image.naturalWidth));
    const context = canvas.getContext('2d', { willReadFrequently: true });
    if (!context) return '';
    context.drawImage(image, 0, 0, canvas.width, canvas.height);
    const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
    let min = 255;
    let max = 0;
    let count = 0;
    for (let index = 0; index + 3 < data.length; index += 4) {
      const value = 0.2126 * data[index] + 0.7152 * data[index + 1] + 0.0722 * data[index + 2];
      if (value < min) min = value;
      if (value > max) max = value;
      count += 1;
    }
    if (!count) return '';
    if (max < 24) return 'black';
    if (max - min < 6) return 'uniform';
    return '';
  } catch (error) {
    // A browser without canvas readback still supports region selection.
    return '';
  }
}

function renderStatus() {
  const status = state.status;
  const attached = Boolean(status && status.attached);
  const lease = status && status.lease ? status.lease : null;
  const readonly = Boolean(lease && lease.mode === 'readonly');
  const pill = byId('attach-status');
  pill.textContent = attached ? (readonly ? 'Attached · read-only' : 'Attached') : 'Disconnected';
  pill.classList.toggle('on', attached && !readonly);
  pill.classList.toggle('warn', attached && readonly);
  pill.classList.toggle('error', Boolean(attached && status && status.error));
  byId('rev').textContent = status && status.rev ? 'rev ' + status.rev : '';

  document.body.classList.toggle('is-live', attached && !state.frozen);
  document.body.classList.toggle('is-frozen', attached && Boolean(state.frozen));
  document.body.classList.toggle('is-readonly', readonly);
  document.body.classList.toggle('has-error', Boolean(attached && status && status.error));

  byId('topbar-device').textContent = attached ? (status.device || 'Device') : 'No device';
  byId('topbar-app').textContent = attached ? (status.app || 'Device surface') : '';
  byId('stage-device-title').textContent = attached
    ? (status.device || 'Device') + ' · ' + (status.platform || 'unknown')
    : 'No device attached';
  byId('stage-app-title').textContent = attached ? (status.app || 'device surface') : '';
  const screen = state.snapshot && state.snapshot.screen ? state.snapshot.screen : null;
  byId('frame-meta').textContent = screen && screen.logical_w
    ? Math.round(screen.logical_w) + ' × ' + Math.round(screen.logical_h)
    : '';

  let note = state.frozen ? 'frozen' : (state.eventsOk ? 'live · ' + state.pollMs + ' ms' : 'reconnecting…');
  if (state.frameNote) note += ' · ' + state.frameNote;
  byId('fps').textContent = note;

  renderDeviceCard(attached, status, lease, readonly);
  renderSessionPanel(attached, status, lease, readonly);

  const banner = byId('lease-banner');
  if (readonly) {
    banner.hidden = false;
    banner.textContent = 'Read-only: run ' + (lease.owner || '(unknown)') +
      ' owns this device. Inspection continues; input is disabled until it finishes.';
  } else {
    banner.hidden = true;
    banner.textContent = '';
  }

  const flutterBanner = byId('flutter-banner');
  const flutterOff = degradedEntry('FLUTTER_SEMANTICS_OFF');
  if (flutterOff) {
    flutterBanner.hidden = false;
    flutterBanner.textContent = flutterOff.message ||
      'Flutter semantics are off: this app exposes no usable accessibility ' +
      'nodes. Labels, roles and test ids are unavailable until a QA/debug ' +
      'build calls Impresario.ensureSemantics().';
  } else {
    flutterBanner.hidden = true;
    flutterBanner.textContent = '';
  }

  const regionToggle = byId('region-toggle');
  regionToggle.disabled = !attached || !state.snapshot || !state.hasFrame;
  regionToggle.classList.toggle('active', state.visualMode);
  regionToggle.setAttribute('aria-pressed', state.visualMode ? 'true' : 'false');
  updateVisualBanner();

  const summary = [];
  if (attached) {
    summary.push((status.device || 'device') + ' · ' + (status.platform || '?'));
    if (status.app) summary.push(status.app);
    summary.push((status.nodes || 0) + ' nodes');
    summary.push(status.settled ? 'settled' : 'updating');
    if (readonly) summary.push('read-only');
    if (state.frozen) summary.push('frozen');
    if (state.selectionStale) summary.push('selection stale');
    else if (state.selectionOffscreen) summary.push('selection offscreen');
    if (status.error) summary.push(status.error);
  } else {
    summary.push('No device attached');
  }
  byId('status-text').textContent = summary.join('  ·  ');

  const empty = byId('stage-empty');
  empty.hidden = attached && state.hasFrame;
  empty.textContent = attached ? 'Waiting for the first frame…' : 'Attach a device to inspect its screen.';

  byId('attach').disabled = attached;
  byId('detach').disabled = !attached;
  byId('freeze').disabled = !attached;
  byId('app-open').disabled = !attached || state.frozen || readonly;
  byId('app-activate').disabled = !attached || state.frozen || readonly;
  byId('app-terminate').disabled = !attached || state.frozen || readonly;
  // No OS surface to return to on the browser runtimes.
  const backgroundCapable = status && !['web', 'webos', 'tizen'].includes(status.platform);
  byId('app-background').hidden = !backgroundCapable;
  byId('app-background').disabled = !attached || state.frozen || readonly;
  byId('app-select').disabled = attached ? (state.frozen || readonly) : false;
  const systemActions = (status && status.system_actions) || [];
  byId('system-notifications').hidden = !systemActions.includes('notifications');
  byId('system-settings').hidden = !systemActions.includes('settings');
  byId('system-notifications').disabled = !attached || state.frozen || readonly;
  byId('system-settings').disabled = !attached || state.frozen || readonly;

  const enabled = attached && !state.frozen && !readonly;
  for (const id of [
    'tap-selected', 'scroll-up', 'scroll-down', 'scroll-left', 'scroll-right',
    'send-key', 'send-type',
  ]) {
    byId(id).disabled = !enabled;
  }
  byId('key-select').disabled = !enabled;
  byId('type-text').disabled = !enabled;
  for (const button of document.querySelectorAll('.dpad button[data-key]')) {
    button.disabled = !enabled;
  }
}

function addDefinition(list, label, value, options) {
  if (value === undefined || value === null || value === '') return;
  const term = document.createElement('dt');
  term.textContent = label;
  const definition = document.createElement('dd');
  definition.textContent = String(value);
  if (options && options.mono) definition.className = 'mono';
  list.appendChild(term);
  list.appendChild(definition);
}

function renderDeviceCard(attached, status, lease, readonly) {
  const container = byId('device-meta');
  clear(container);
  if (!attached) {
    container.textContent = 'Attach a device to start an inspection session.';
    return;
  }
  const card = document.createElement('div');
  card.className = 'device-card';
  const title = document.createElement('div');
  title.className = 'device-card-title';
  const name = document.createElement('span');
  name.textContent = status.device || 'Device';
  title.appendChild(name);
  const platform = document.createElement('span');
  platform.className = 'platform-chip';
  platform.textContent = status.platform || 'unknown';
  title.appendChild(platform);
  card.appendChild(title);

  const sub = document.createElement('div');
  sub.className = 'device-card-sub';
  sub.textContent = status.app ? 'Application · ' + status.app : 'Device surface';
  card.appendChild(sub);

  const grid = document.createElement('dl');
  grid.className = 'device-card-grid';
  addDefinition(grid, 'State', status.settled ? 'Settled' : 'Updating');
  addDefinition(grid, 'Nodes', String(status.nodes || 0));
  addDefinition(grid, 'Lease', readonly ? 'read-only' : 'interactive');
  if (lease && lease.owner) addDefinition(grid, 'Owner', lease.owner);
  if (status.layer) addDefinition(grid, 'Layer', status.layer === 'b' ? 'Flutter bridge' : 'Accessibility');
  if (status.error) addDefinition(grid, 'Error', status.error);
  card.appendChild(grid);
  container.appendChild(card);
}

function renderSessionPanel(attached, status, lease, readonly) {
  const connection = byId('session-status');
  const acquisition = byId('session-acquisition');
  const capabilities = byId('session-caps');
  const meta = byId('session-meta');
  const raw = byId('session-raw');
  if (!connection || !acquisition || !capabilities || !meta || !raw) return;
  clear(connection);
  clear(acquisition);
  clear(capabilities);
  clear(meta);

  addDefinition(connection, 'State', attached ? 'Attached' : 'Detached');
  if (attached) {
    addDefinition(connection, 'Device', status.device || '—', { mono: true });
    addDefinition(connection, 'Platform', status.platform || '—');
    addDefinition(connection, 'Application', status.app || 'device surface');
    addDefinition(connection, 'Session', status.session_id || '—', { mono: true });
    addDefinition(connection, 'Lease', readonly ? 'read-only' : 'interactive');
    if (lease && lease.owner) addDefinition(connection, 'Lease owner', lease.owner);
    if (status.layer) addDefinition(connection, 'Acquisition layer', status.layer === 'b' ? 'B · Flutter bridge' : 'A · accessibility');
    if (status.error) addDefinition(connection, 'Error', status.error);
  } else {
    addDefinition(connection, 'Device', 'No device attached');
  }

  if (attached) {
    addDefinition(acquisition, 'Revision', String(status.rev || 0), { mono: true });
    addDefinition(acquisition, 'Nodes', String(status.nodes || 0));
    addDefinition(acquisition, 'Settled', status.settled ? 'yes' : 'no');
    addDefinition(acquisition, 'Acquisition', (status.acquisition_ms || 0) + ' ms');
    addDefinition(acquisition, 'Sync', state.frozen ? 'frozen' : (state.eventsOk ? 'live' : 'reconnecting'));
    if (state.meta && state.meta.poll_interval_ms) addDefinition(acquisition, 'Poll interval', state.meta.poll_interval_ms + ' ms');
    if (status.truncated) addDefinition(acquisition, 'Partial', 'node or depth budget reached');
  } else {
    addDefinition(acquisition, 'Status', 'No active acquisition');
  }

  const capabilitiesList = [];
  if (attached) {
    capabilitiesList.push(['Inspector', 'active']);
    capabilitiesList.push(['Input', readonly ? 'read-only' : 'interactive']);
    if (status.layer) capabilitiesList.push(['Layer', status.layer === 'b' ? 'Flutter bridge' : 'Accessibility']);
    for (const action of status.system_actions || []) capabilitiesList.push(['System', action]);
    if (state.snapshot && state.snapshot.degraded && state.snapshot.degraded.length) {
      capabilitiesList.push(['Degraded', String(state.snapshot.degraded.length)]);
    }
  }
  if (!capabilitiesList.length) {
    const empty = document.createElement('span');
    empty.className = 'muted';
    empty.textContent = 'Attach a device to inspect capabilities.';
    capabilities.appendChild(empty);
  } else {
    for (const [label, value] of capabilitiesList) {
      const chip = document.createElement('span');
      chip.className = 'chip ' + (value === 'read-only' ? 'warn' : 'good');
      chip.textContent = label + ' · ' + value;
      capabilities.appendChild(chip);
    }
  }

  if (state.meta) {
    const metaRows = [];
    const addMeta = (label, value, options) => {
      if (value === undefined || value === null || value === '') return;
      addDefinition(meta, label, value, options);
      metaRows.push(label);
    };
    addMeta('Workspace', state.meta.workspace, { mono: true });
    addMeta('URL', state.meta.url, { mono: true });
    addMeta('Version', state.meta.version);
    if (state.meta.uptime_ms !== undefined) addMeta('Uptime', formatDuration(state.meta.uptime_ms));
    addMeta('Bind', state.meta.bind, { mono: true });
    addMeta('Token', state.meta.token_required === undefined ? '' : (state.meta.token_required ? 'required' : 'loopback only'));
    if (!metaRows.length) addDefinition(meta, 'Workspace', 'Not reported by this server');
  } else {
    addDefinition(meta, 'Workspace', 'Loading…');
  }

  const diagnostic = {
    rev: status && status.rev || 0,
    settled: Boolean(status && status.settled),
    screen: state.snapshot && state.snapshot.screen ? state.snapshot.screen : null,
    node_count: state.snapshot && Array.isArray(state.snapshot.nodes) ? state.snapshot.nodes.length : 0,
    degraded: state.snapshot && state.snapshot.degraded ? state.snapshot.degraded : [],
  };
  raw.textContent = JSON.stringify(diagnostic, null, 2);
}

function formatDuration(milliseconds) {
  const seconds = Math.max(0, Math.floor(milliseconds / 1000));
  if (seconds < 60) return seconds + ' s';
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return minutes + ' min ' + (seconds % 60) + ' s';
  const hours = Math.floor(minutes / 60);
  return hours + ' h ' + (minutes % 60) + ' min';
}

async function refreshStatus() {
  const data = await api('/api/status');
  state.meta = data;
  state.pollMs = data.poll_interval_ms || 250;
  if (!state.freezeInitialized) {
    state.freezeInitialized = true;
    state.frozen = Boolean(data.frozen);
    byId('freeze').checked = state.frozen;
  }
  if (Array.isArray(data.keys) && data.keys.length) populateKeys(data.keys);
  applyStatus(data.status);
}

async function pollStatus() {
  if (document.hidden) return;
  try {
    const data = await api('/api/status');
    state.meta = data;
    state.pollMs = data.poll_interval_ms || state.pollMs;
    applyStatus(data.status);
  } catch (error) {
    state.eventsOk = false;
    renderStatus();
  }
}

async function refreshDevices() {
  const data = await api('/api/devices');
  state.devices = data.devices || [];
  const select = byId('device-select');
  const previous = select.value;
  clear(select);
  for (const device of state.devices) {
    const option = document.createElement('option');
    option.value = device.name;
    option.textContent = device.name + ' · ' + device.platform + (device.attached ? ' · attached' : '');
    select.appendChild(option);
  }
  const wanted = data.attached || previous;
  if (wanted) select.value = wanted;
  if (!select.value && select.options.length > 0) select.selectedIndex = 0;
}

function selectedPlatform() {
  const name = byId('device-select').value;
  const device = (state.devices || []).find((entry) => entry.name === name);
  return device ? device.platform : '';
}

async function refreshSelectedDeviceApps() {
  const platform = selectedPlatform();
  try {
    await refreshApps(platform || undefined);
  } catch (error) {
    toast(error.message, true);
  }
}

async function attachDevice() {
  const name = byId('device-select').value;
  if (!name) {
    toast('Choose a device first.', true);
    return;
  }
  const app = byId('app-select').value || null;
  try {
    const data = await api('/api/attach', { body: { device: name, app } });
    applyStatus(data.status);
    if (data.status && data.status.error) toast(data.status.error, true);
    else toast('Attached to ' + name + (app ? ' with ' + app : '') + '.');
    await Promise.all([refreshStatus(), refreshDevices(), refreshApps()]);
    await refreshSnapshot();
    loadScreenshot();
  } catch (error) {
    toast(error.message, true);
  }
}

async function refreshApps(platform) {
  const query = platform ? '?platform=' + encodeURIComponent(platform) : '';
  const data = await api('/api/apps' + query);
  const select = byId('app-select');
  const previous = select.value || (data.current || '');
  clear(select);
  const deviceOnly = document.createElement('option');
  deviceOnly.value = '';
  deviceOnly.textContent = 'No app (device only)';
  select.appendChild(deviceOnly);
  for (const app of data.apps || []) {
    const option = document.createElement('option');
    option.value = app.name;
    const platforms = Object.keys(app.ids || {});
    option.textContent = app.name + (platforms.length ? ' · ' + platforms.join(', ') : '');
    select.appendChild(option);
  }
  const wanted = data.current || previous;
  if (wanted) select.value = wanted;
  if (!select.value) select.value = '';
}

async function switchApp(op) {
  const name = byId('app-select').value;
  if (!name && op === 'background') {
    // No app selected: Home is a pure system transition (e.g. leaving
    // Settings), so send the key instead of targeting an app.
    await sendKey('home');
    await refreshSnapshot();
    loadScreenshot();
    return;
  }
  if (!name) {
    toast('Choose an app first.', true);
    return;
  }
  const verbs = {
    launch: 'Launched ', activate: 'Activated ', terminate: 'Terminated ',
    background: 'Sent to the background: ',
  };
  try {
    const data = await api('/api/app', { body: { app: name, op } });
    applyStatus(data.status);
    toast(verbs[op] + name + (op === 'background' ? ' (system surface now).' : '.'));
    await Promise.all([refreshStatus(), refreshApps()]);
    await refreshSnapshot();
    loadScreenshot();
  } catch (error) {
    if (error.code === 'APP_SWITCH_REQUIRES_ATTACH') {
      // The native TV transports own the app process; re-attach with the
      // chosen app instead of pretending a live switch happened.
      const device = state.status && state.status.device;
      if (device) {
        try {
          const data = await api('/api/attach', { body: { device, app: name } });
          applyStatus(data.status);
          toast('Re-attached to ' + device + ' with ' + name + ' (this transport binds one app per session).');
          await Promise.all([refreshStatus(), refreshDevices(), refreshApps()]);
          await refreshSnapshot();
          loadScreenshot();
          return;
        } catch (attachError) {
          toast(attachError.message, true);
          return;
        }
      }
    }
    toast(error.message, true);
  }
}

async function openSystem(action) {
  try {
    const data = await api('/api/system', { body: { action } });
    applyStatus(data.status);
    toast(action === 'notifications' ? 'Opened notifications.' : 'Opened settings.');
    await Promise.all([refreshStatus(), refreshApps()]);
    await new Promise((resolve) => setTimeout(resolve, 400));
    await refreshSnapshot();
    loadScreenshot();
  } catch (error) {
    toast(error.message, true);
  }
}

async function detachDevice() {
  try {
    await api('/api/detach', { body: {} });
    clearSnapshot();
    await Promise.all([refreshStatus(), refreshDevices()]);
    toast('Detached.');
  } catch (error) {
    toast(error.message, true);
  }
}

function clearSnapshot() {
  state.snapshot = null;
  state.nodeIndex = new Map();
  state.selectedId = 0;
  state.selectedFingerprint = null;
  state.selectedNode = null;
  state.selectionStale = false;
  state.selectionOffscreen = false;
  state.detailsFor = 0;
  state.detailsKey = '';
  state.detailsSeq += 1;
  state.detailsStale = false;
  state.suggestions = [];
  state.matchIds.clear();
  state.matchSource = '';
  state.locatorFilter = null;
  state.hoverId = 0;
  state.rows = [];
  state.pendingRevealId = 0;
  state.hasFrame = false;
  state.frameNote = '';
  state.frameTone = '';
  state.visualMode = false;
  state.visualAuto = false;
  state.visualRect = null;
  state.visualLocator = '';
  state.screenshotFailures = 0;
  clearTimeout(state.screenshotTimer);
  byId('region-toggle').classList.remove('active');
  byId('region-toggle').setAttribute('aria-pressed', 'false');
  byId('stage').classList.remove('region-select');
  byId('screenshot').removeAttribute('src');
  byId('details').textContent = 'Select an element in the tree or on the screenshot.';
  byId('details-breadcrumb').textContent = '';
  clear(byId('suggestions'));
  clear(byId('locator-result'));
  byId('tree-filter').value = '';
  state.filter = '';
  syncTreeFilterClear();
  cancelComposerWork();
  state.composer.selectionId = 0;
  state.composer.selectionKey = '';
  state.composer.selectionLabel = '';
  state.composer.locator = '';
  state.composer.locatorTouched = false;
  state.composer.locatorInfo = null;
  renderTree();
  renderComposer();
  drawOverlay();
  renderStatus();
}

async function toggleFreeze() {
  const frozen = byId('freeze').checked;
  const previous = state.frozen;
  // Apply the client-side gate immediately: an SSE update can arrive while
  // the freeze request is still in flight.
  state.frozen = frozen;
  if (frozen) clearTimeout(state.screenshotTimer);
  renderStatus();
  try {
    await api('/api/freeze', { body: { frozen } });
    if (frozen) {
      toast('Frozen. Live updates are paused; the inspector keeps tracking.');
    } else {
      await refreshSnapshot();
      loadScreenshot();
      toast('Live updates resumed.');
    }
    renderStatus();
  } catch (error) {
    state.frozen = previous;
    byId('freeze').checked = previous;
    renderStatus();
    toast(error.message, true);
  }
}

// ---------------------------------------------------------------------------
// Snapshot, tree and selection
// ---------------------------------------------------------------------------

function findNode(id) {
  return state.nodeIndex.get(id) || null;
}

function fingerprintOf(node) {
  return {
    role: node.role || '',
    name: node.name || '',
    text: node.text || '',
    test_id: node.test_id || '',
    native_id: node.native_id || '',
  };
}

function nodeKey(node) {
  if (!node) return '';
  const bounds = node.bounds
    ? [Math.round(node.bounds.x), Math.round(node.bounds.y), Math.round(node.bounds.w), Math.round(node.bounds.h)].join(',')
    : '';
  return [
    node.id, node.role, node.name, node.text, node.value, node.test_id, node.native_id,
    bounds, node.visible_fraction,
    node.state ? JSON.stringify(node.state) : '',
    node.scroll ? JSON.stringify(node.scroll) : '',
  ].join('|');
}

function remapSelection(fingerprint) {
  if (!state.snapshot || !fingerprint) return null;
  const candidates = state.snapshot.nodes.filter((node) =>
    (node.role || '') === fingerprint.role &&
    (node.name || '') === fingerprint.name &&
    (node.test_id || '') === fingerprint.test_id
  );
  if (candidates.length === 1) return candidates[0];
  const byText = candidates.filter((node) => (node.text || '') === fingerprint.text);
  if (byText.length === 1) return byText[0];
  const byNative = candidates.filter((node) => (node.native_id || '') === fingerprint.native_id);
  return byNative.length === 1 ? byNative[0] : null;
}

function setSnapshot(snapshot) {
  if (!snapshot || !Array.isArray(snapshot.nodes)) return;
  state.snapshot = snapshot;
  state.nodeIndex = new Map(snapshot.nodes.map((node) => [node.id, node]));
  onSnapshot();
}

function onSnapshot() {
  if (!state.snapshot) {
    state.rows = [];
    renderTree();
    drawOverlay();
    renderStatus();
    return;
  }
  syncVisualFallback();
  resolveSelection();
  buildRows();
  renderTree();
  drawOverlay();
  renderStatus();
  if (state.pendingRevealId) {
    const wanted = state.pendingRevealId;
    state.pendingRevealId = 0;
    revealRow(wanted);
  }
  maybeLoadDetails();
  // Keep a live locator filter accurate when the tree changes: snapshot ids
  // can shift between acquisitions.
  if (state.locatorFilter && state.snapshot &&
      state.locatorFilter.rev !== state.snapshot.rev &&
      state.filter.trim() && looksLikeLocator(state.filter.trim())) {
    runFilter();
  }
  syncComposerSelection();
}

function resolveSelection() {
  if (!state.selectedId && !state.selectedFingerprint) return;
  const current = findNode(state.selectedId);
  if (current) {
    state.selectedNode = current;
    state.selectedFingerprint = fingerprintOf(current);
    state.selectionStale = false;
    state.selectionOffscreen = current.visible_fraction === 0 ||
      Boolean(current.state && current.state.hidden_by_a11y);
    state.detailsStale = false;
    return;
  }
  const remapped = remapSelection(state.selectedFingerprint);
  if (remapped) {
    const previous = state.selectedId;
    state.selectedId = remapped.id;
    state.selectedNode = remapped;
    state.selectedFingerprint = fingerprintOf(remapped);
    state.selectionStale = false;
    state.selectionOffscreen = remapped.visible_fraction === 0;
    state.detailsStale = false;
    if (previous) toast('Selection remapped to e' + remapped.id + '.');
    return;
  }
  state.selectionStale = true;
  state.selectionOffscreen = false;
  // Render the stale banner once instead of rebuilding it on every poll.
  if (!state.detailsStale && state.selectedNode) {
    state.detailsStale = true;
    renderDetails(state.selectedNode, { stale: true });
  }
}

function maybeLoadDetails() {
  if (!state.selectedId) return;
  const node = findNode(state.selectedId);
  if (!node) return;
  const key = nodeKey(node);
  if (state.detailsFor === node.id && state.detailsKey === key) return;
  loadDetails(node.id, key);
}

async function refreshSnapshot() {
  try {
    const data = await api('/api/snapshot');
    if (data.status && data.status.status) {
      state.meta = data.status;
      applyStatus(data.status.status);
    }
    setSnapshot(data);
  } catch (error) {
    if (error.code === 'NO_SNAPSHOT') {
      state.snapshot = null;
      state.nodeIndex = new Map();
      onSnapshot();
      return;
    }
    toast(error.message, true);
  }
}

function buildRows() {
  state.rows = [];
  if (!state.snapshot || !Array.isArray(state.snapshot.nodes)) return;
  const nodes = state.snapshot.nodes;

  let keep = null;
  if (state.locatorFilter) {
    keep = new Set(state.locatorFilter.ids);
  } else if (state.filter.trim()) {
    const needle = state.filter.trim().toLowerCase();
    const matching = new Set();
    const textOf = (node) => [node.role, node.name, node.text, node.value, node.test_id, node.native_id]
      .filter(Boolean).join(' ').toLowerCase();
    for (const node of nodes) {
      if (textOf(node).includes(needle)) matching.add(node.id);
    }
    keep = matching;
  }

  const byParent = new Map();
  for (const node of nodes) {
    const parent = node.parent_id || 0;
    if (!byParent.has(parent)) byParent.set(parent, []);
    byParent.get(parent).push(node);
  }
  const rows = [];
  const seen = new Set();
  const walk = (node, depth) => {
    if (seen.has(node.id)) return;
    seen.add(node.id);
    const children = byParent.get(node.id) || [];
    // A filter must reveal matches even inside collapsed branches.
    const expanded = Boolean(keep) || !state.collapsed.has(node.id);
    rows.push({ node, depth, hasChildren: children.length > 0, expanded });
    if (expanded) {
      for (const child of children) walk(child, depth + 1);
    }
  };
  for (const root of byParent.get(0) || []) walk(root, 0);
  for (const node of nodes) {
    if (!seen.has(node.id)) rows.push({ node, depth: 0, hasChildren: false, expanded: false });
  }

  if (!keep) {
    state.rows = rows;
    return;
  }
  // Keep ancestors so matched nodes stay reachable in the tree.
  const index = new Map(nodes.map((node) => [node.id, node]));
  const visible = new Set(keep);
  for (const id of keep) {
    let current = index.get(id);
    let guard = 0;
    while (current && guard < 400) {
      visible.add(current.id);
      current = index.get(current.parent_id || 0);
      guard += 1;
    }
  }
  state.rows = rows.filter((row) => visible.has(row.node.id));
}

function renderTree() {
  const tree = byId('tree');
  if (!state.rows.length) {
    clear(tree);
    tree.dataset.ready = '';
    const empty = document.createElement('div');
    empty.className = 'tree-empty';
    if (state.locatorFilter) empty.textContent = 'No nodes match this locator.';
    else if (state.filter.trim()) empty.textContent = 'No elements match this search.';
    else empty.textContent = 'No accessible elements in the current view.';
    tree.appendChild(empty);
    updateTreeCount();
    return;
  }
  if (tree.dataset.ready !== '1') {
    clear(tree);
    const spacer = document.createElement('div');
    spacer.className = 'tree-spacer';
    const layer = document.createElement('div');
    layer.className = 'tree-layer';
    tree.appendChild(spacer);
    tree.appendChild(layer);
    tree.dataset.ready = '1';
  }
  const spacer = tree.querySelector('.tree-spacer');
  const layer = tree.querySelector('.tree-layer');
  if (!spacer || !layer) return;
  spacer.style.height = (state.rows.length * ROW_HEIGHT) + 'px';
  const height = tree.clientHeight || 320;
  const start = Math.max(0, Math.floor(tree.scrollTop / ROW_HEIGHT) - 8);
  const end = Math.min(state.rows.length, Math.ceil((tree.scrollTop + height) / ROW_HEIGHT) + 8);
  clear(layer);
  layer.style.transform = 'translateY(' + (start * ROW_HEIGHT) + 'px)';
  const fragment = document.createDocumentFragment();
  for (let i = start; i < end; i += 1) {
    fragment.appendChild(rowElement(state.rows[i]));
  }
  layer.appendChild(fragment);
  updateTreeCount();
}

function updateTreeCount() {
  const element = byId('tree-count');
  if (!element) return;
  element.classList.remove('error');
  const total = state.snapshot && Array.isArray(state.snapshot.nodes) ? state.snapshot.nodes.length : 0;
  if (state.locatorFilter) {
    element.textContent = state.locatorFilter.count + ' match' +
      (state.locatorFilter.count === 1 ? '' : 'es') + ' · ' + total + ' nodes';
    element.classList.add('ok');
  } else if (state.filter.trim()) {
    element.textContent = state.rows.length + ' shown · ' + total + ' nodes';
    element.classList.remove('ok');
  } else {
    element.textContent = total + ' nodes';
    element.classList.remove('ok');
  }
}

function rowElement(row) {
  const node = row.node;
  const element = document.createElement('div');
  element.className = 'tree-row';
  element.setAttribute('role', 'treeitem');
  element.setAttribute('aria-level', String(row.depth + 1));
  element.setAttribute('aria-selected', node.id === state.selectedId ? 'true' : 'false');
  if (row.hasChildren) element.setAttribute('aria-expanded', row.expanded ? 'true' : 'false');
  element.tabIndex = -1;
  element.dataset.id = String(node.id);
  element.style.paddingLeft = (6 + row.depth * 14) + 'px';
  if (node.id === state.selectedId) element.classList.add('selected');
  if (node.id === state.hoverId) element.classList.add('hover');
  if (state.matchIds.has(node.id)) element.classList.add('match');
  if (node.visible_fraction === 0) element.classList.add('offscreen');

  const twisty = document.createElement('span');
  twisty.className = 'twisty';
  twisty.textContent = row.hasChildren ? (row.expanded ? '▾' : '▸') : '·';
  if (row.hasChildren) {
    twisty.addEventListener('click', (event) => {
      event.stopPropagation();
      toggleCollapsed(node.id);
    });
  }
  element.appendChild(twisty);

  const role = document.createElement('span');
  role.className = 'role';
  role.textContent = node.role || 'generic';
  element.appendChild(role);

  const label = document.createElement('span');
  label.className = 'name';
  const name = node.name || node.text || node.label || node.placeholder || node.value || '';
  label.textContent = name.length > 90 ? name.slice(0, 90) + '…' : name;
  label.title = name;
  element.appendChild(label);

  const badges = document.createElement('span');
  badges.className = 'badges';
  const addBadge = (text, tone) => {
    const badge = document.createElement('span');
    badge.className = 'badge' + (tone ? ' ' + tone : '');
    badge.textContent = text;
    badges.appendChild(badge);
  };
  if (node.state && node.state.focused) addBadge('focus', 'focused');
  if (node.state && node.state.selected) addBadge('selected', 'selected');
  if (node.state && node.state.checked === true) addBadge('checked');
  if (node.state && node.state.disabled) addBadge('disabled', 'disabled');
  if (node.secure) addBadge('secure');
  if (node.children_hidden_count) addBadge('+' + node.children_hidden_count);
  if (badges.children.length) element.appendChild(badges);

  const reference = document.createElement('span');
  reference.className = 'ref';
  reference.textContent = 'e' + node.id;
  element.appendChild(reference);

  const bounds = node.bounds
    ? Math.round(node.bounds.x) + ',' + Math.round(node.bounds.y) + ' ' +
      Math.round(node.bounds.w) + '×' + Math.round(node.bounds.h)
    : '';
  element.title = [
    'e' + node.id,
    node.role || 'generic',
    node.name || node.text || '',
    node.test_id ? 'testid=' + node.test_id : '',
    bounds,
  ].filter(Boolean).join('  ');

  element.addEventListener('click', (event) => {
    event.stopPropagation();
    selectNode(node.id);
  });
  element.addEventListener('dblclick', (event) => {
    event.stopPropagation();
    toggleCollapsed(node.id);
  });
  element.addEventListener('mouseenter', () => setHover(node.id));
  element.addEventListener('mouseleave', () => setHover(0));
  return element;
}

function updateTreeClasses() {
  const tree = byId('tree');
  for (const element of tree.querySelectorAll('.tree-row')) {
    const id = Number(element.dataset.id);
    element.classList.toggle('selected', id === state.selectedId);
    element.classList.toggle('hover', id === state.hoverId);
    element.classList.toggle('match', state.matchIds.has(id));
    element.setAttribute('aria-selected', id === state.selectedId ? 'true' : 'false');
  }
}

function toggleCollapsed(id) {
  if (state.collapsed.has(id)) state.collapsed.delete(id);
  else state.collapsed.add(id);
  buildRows();
  renderTree();
}

function expandAll() {
  state.collapsed.clear();
  buildRows();
  renderTree();
}

function collapseAll() {
  if (!state.snapshot) return;
  for (const node of state.snapshot.nodes) state.collapsed.add(node.id);
  buildRows();
  renderTree();
}

function setHover(id) {
  if (state.hoverId === id) return;
  state.hoverId = id;
  updateTreeClasses();
  drawOverlay();
}

function selectNode(id, options) {
  const node = findNode(id);
  if (!node) return;
  const changed = state.selectedId !== id;
  state.selectedId = id;
  state.selectedNode = node;
  state.selectedFingerprint = fingerprintOf(node);
  state.selectionStale = false;
  state.selectionOffscreen = node.visible_fraction === 0 ||
    Boolean(node.state && node.state.hidden_by_a11y);
  state.detailsStale = false;
  if (changed) {
    state.detailsFor = 0;
    state.detailsKey = '';
    state.suggestions = [];
    clear(byId('suggestions'));
    byId('details').textContent = 'Loading…';
  }
  if (options && options.reveal) {
    revealRow(id);
  } else {
    updateTreeClasses();
  }
  drawOverlay();
  renderStatus();
  maybeLoadDetails();
  syncComposerSelection();
}

function revealRow(id) {
  const index = state.rows.findIndex((row) => row.node.id === id);
  if (index < 0) return;
  const tree = byId('tree');
  const top = index * ROW_HEIGHT;
  const height = tree.clientHeight || 320;
  if (top < tree.scrollTop) tree.scrollTop = top;
  else if (top + ROW_HEIGHT > tree.scrollTop + height) tree.scrollTop = top + ROW_HEIGHT - height;
  renderTree();
  updateTreeClasses();
}

function moveSelection(delta) {
  if (!state.rows.length) return;
  const index = state.rows.findIndex((row) => row.node.id === state.selectedId);
  const next = index < 0 ? 0 : Math.max(0, Math.min(state.rows.length - 1, index + delta));
  const row = state.rows[next];
  if (row) {
    selectNode(row.node.id, { reveal: true });
    focusTreeRow(row.node.id);
  }
}

function focusTreeRow(id) {
  if (!id) return;
  const element = document.querySelector('#tree .tree-row[data-id="' + id + '"]');
  if (element) element.focus({ preventScroll: true });
}

async function loadDetails(id, key) {
  const seq = state.detailsSeq + 1;
  state.detailsSeq = seq;
  state.detailsFor = id;
  state.detailsKey = key;
  try {
    const node = await api('/api/node?id=' + id);
    const suggestions = await api('/api/node/suggest?id=' + id).catch(() => null);
    if (seq !== state.detailsSeq || state.selectedId !== id) return;
    state.selectedNode = node;
    if (!findNode(id)) {
      // The node disappeared while the request was in flight; keep the stale
      // banner instead of presenting the response as current.
      state.selectionStale = true;
      state.detailsStale = true;
      renderDetails(node, { stale: true });
      return;
    }
    if (suggestions) state.suggestions = suggestions.suggestions || [];
    state.detailsStale = false;
    renderDetails(node, { stale: false });
    if (suggestions) {
      renderSuggestions(suggestions);
      applyComposerSuggestions(state.suggestions);
    }
  } catch (error) {
    if (seq !== state.detailsSeq || state.selectedId !== id) return;
    // Let the next snapshot retry the details request.
    state.detailsFor = 0;
    state.detailsKey = '';
    if (state.selectedNode) renderDetails(state.selectedNode, { stale: true, error: error.message });
  }
}

function renderDetails(node, options) {
  const details = byId('details');
  const breadcrumb = byId('details-breadcrumb');
  clear(details);
  if (breadcrumb) breadcrumb.textContent = '';
  if (!node) {
    details.textContent = 'Select an element in the tree or on the screenshot.';
    return;
  }
  const settings = options || {};
  if (breadcrumb) breadcrumb.textContent = breadcrumbOf(node);

  if (settings.stale) {
    const banner = document.createElement('div');
    banner.className = 'banner warn';
    banner.textContent = state.selectionOffscreen
      ? 'The selected node is outside the viewport. Showing the last known state.'
      : 'The selected node is no longer in the current snapshot. Showing the last known state.';
    details.appendChild(banner);
    const actions = document.createElement('div');
    actions.className = 'button-row';
    if (state.selectionOffscreen || node.bounds) {
      actions.appendChild(makeButton('Scroll to reveal', scrollToReveal, 'button button-secondary'));
    }
    actions.appendChild(makeButton('Refresh snapshot', refreshSnapshot, 'button button-secondary'));
    details.appendChild(actions);
    if (settings.error) {
      const error = document.createElement('div');
      error.className = 'meta error';
      error.textContent = settings.error;
      details.appendChild(error);
    }
  }

  const header = document.createElement('div');
  header.className = 'details-header';
  const glyph = document.createElement('div');
  glyph.className = 'details-glyph';
  glyph.textContent = (node.role || 'node').slice(0, 2).toUpperCase();
  header.appendChild(glyph);
  const title = document.createElement('div');
  title.className = 'details-title';
  const role = document.createElement('div');
  role.className = 'details-role';
  role.textContent = node.role || 'generic';
  title.appendChild(role);
  const name = document.createElement('div');
  name.className = 'details-name';
  name.textContent = node.name || node.text || node.value || node.test_id || 'Unnamed element';
  title.appendChild(name);
  const ref = document.createElement('div');
  ref.className = 'details-ref';
  ref.textContent = node.ref || ('e' + node.id);
  title.appendChild(ref);
  header.appendChild(title);
  details.appendChild(header);

  const badges = document.createElement('div');
  badges.className = 'details-badges';
  const addBadge = (text, tone) => {
    if (!text) return;
    const badge = document.createElement('span');
    badge.className = 'badge' + (tone ? ' ' + tone : '');
    badge.textContent = text;
    badges.appendChild(badge);
  };
  if (node.visible_fraction === 0) addBadge('offscreen', 'warn');
  if (node.state && node.state.focused) addBadge('focused', 'good');
  if (node.state && node.state.selected) addBadge('selected', 'good');
  if (node.state && node.state.checked === true) addBadge('checked');
  if (node.state && node.state.disabled) addBadge('disabled', 'warn');
  if (node.secure) addBadge('secure value', 'warn');
  if (node.children_hidden_count) addBadge('+' + node.children_hidden_count + ' hidden');
  if (node.test_id) addBadge('testid');
  if (node.widget_type) addBadge('Flutter widget');
  if (badges.children.length) details.appendChild(badges);

  const tabs = document.createElement('div');
  tabs.className = 'details-tabs';
  const tabDefinitions = [
    ['overview', 'Overview'],
    ['attributes', 'Attributes'],
    ['raw', 'Raw'],
  ];
  let activeTab = state.ui.detailsTab || 'overview';
  if (activeTab === 'raw' && !node.raw) activeTab = 'overview';
  const content = document.createElement('div');
  content.className = 'details-content';
  for (const [key, label] of tabDefinitions) {
    const tab = document.createElement('button');
    tab.type = 'button';
    tab.className = 'details-tab' + (key === activeTab ? ' is-active' : '');
    tab.textContent = label;
    tab.setAttribute('aria-pressed', key === activeTab ? 'true' : 'false');
    tab.addEventListener('click', () => {
      state.ui.detailsTab = key;
      try { localStorage.setItem(DETAILS_TAB_KEY, key); } catch (error) { /* private mode */ }
      renderDetails(state.selectedNode || node, { stale: state.detailsStale });
    });
    tabs.appendChild(tab);
  }
  details.appendChild(tabs);

  const bounds = node.bounds
    ? Math.round(node.bounds.x) + ', ' + Math.round(node.bounds.y) + '  ·  ' +
      Math.round(node.bounds.w) + ' × ' + Math.round(node.bounds.h)
    : '';
  const visible = node.visible_fraction === undefined
    ? ''
    : Math.round(node.visible_fraction * 100) + '%';

  if (activeTab === 'raw') {
    const pre = document.createElement('pre');
    pre.textContent = JSON.stringify(node.raw || {}, null, 2);
    content.appendChild(pre);
  } else {
    const list = document.createElement('dl');
    const fields = activeTab === 'overview'
      ? [
        ['Role', node.role],
        ['Name', node.name],
        ['Text', node.text],
        ['Value', node.secure ? '***' : node.value],
        ['Test id', node.test_id],
        ['Native id', node.native_id],
        ['Bounds', bounds],
        ['Visible', visible],
        ['State', stateSummary(node.state)],
        ['Scroll', scrollSummary(node.scroll)],
        ['Widget', node.widget_type],
        ['Source', node.source_location],
        ['Children', node.children === undefined ? '' : String(node.children)],
      ]
      : [
        ['Ref', node.ref || ('e' + node.id)],
        ['Role', node.role],
        ['Name', node.name],
        ['Text', node.text],
        ['Value', node.secure ? '***' : node.value],
        ['Test id', node.test_id],
        ['Native id', node.native_id],
        ['Widget', node.widget_type],
        ['Widget key', node.widget_key],
        ['Source', node.source_location],
        ['Bounds', bounds],
        ['Visible', visible],
        ['State', stateSummary(node.state)],
        ['Scroll', scrollSummary(node.scroll)],
        ['CSS', node.css_selector],
        ['XPath', node.xpath],
        ['Children', node.children === undefined ? '' : String(node.children)],
        ['Hidden children', node.children_hidden_count ? String(node.children_hidden_count) : ''],
        ['Secure', node.secure ? 'yes · value masked' : ''],
      ];
    for (const [label, value] of fields) {
      if (value === undefined || value === null || value === '') continue;
      const term = document.createElement('dt');
      term.textContent = label;
      const definition = document.createElement('dd');
      definition.textContent = String(value);
      if (['Ref', 'Native id', 'Test id', 'Widget key', 'Source', 'CSS', 'XPath', 'Bounds'].includes(label)) {
        definition.className = 'mono';
      }
      list.appendChild(term);
      list.appendChild(definition);
    }
    content.appendChild(list);
  }
  details.appendChild(content);

  const actions = document.createElement('div');
  actions.className = 'details-actions';
  actions.appendChild(makeButton('Add to scene', focusComposer, 'button button-primary small'));
  const best = state.suggestions.length ? state.suggestions[0].locator : '';
  actions.appendChild(makeButton('Copy locator', () => copyText(best, 'Locator'),
    'button button-secondary small'));
  actions.appendChild(makeButton('Copy ref', () => copyText(node.ref || ('e' + node.id), 'Ref'),
    'button button-secondary small'));
  actions.appendChild(makeButton('Copy JSON', () => copyText(JSON.stringify(node, null, 2), 'Node JSON'),
    'button button-secondary small'));
  details.appendChild(actions);
}

function breadcrumbOf(node) {
  const parts = [];
  let current = node;
  let guard = 0;
  while (current && guard < 8) {
    const label = (current.role || 'node') +
      (current.name || current.text ? ' "' + (current.name || current.text).slice(0, 24) + '"' : '');
    parts.unshift(label);
    current = current.parent_id ? state.nodeIndex.get(current.parent_id) : null;
    guard += 1;
  }
  return parts.join(' › ');
}

function stateSummary(nodeState) {
  if (!nodeState) return '';
  const names = [
    'focused', 'selected', 'checked', 'expanded', 'pressed',
    'disabled', 'readonly', 'required', 'hidden_by_a11y',
  ];
  return names
    .filter((name) => nodeState[name] === true)
    .join(', ');
}

function scrollSummary(scroll) {
  if (!scroll) return '';
  const parts = [];
  if (scroll.axis) parts.push(scroll.axis);
  if (scroll.can_scroll_forward) parts.push('more forward');
  if (scroll.can_scroll_backward) parts.push('more backward');
  return parts.join(', ');
}

async function scrollToReveal() {
  const node = state.selectedNode;
  const screen = state.snapshot && state.snapshot.screen ? state.snapshot.screen : {};
  let direction = 'down';
  if (node && node.bounds && screen.logical_h) {
    if (node.bounds.y + node.bounds.h <= 0) direction = 'up';
    else if (node.bounds.y >= screen.logical_h) direction = 'down';
    else direction = node.bounds.y < screen.logical_h / 2 ? 'up' : 'down';
  }
  await sendScroll(direction, 3);
  await refreshSnapshot();
}

function renderSuggestions(data) {
  const container = byId('suggestions');
  clear(container);
  const suggestions = (data && data.suggestions) || [];
  if (!suggestions.length) {
    container.textContent = state.selectedId
      ? 'No ranked locator candidates for this element.'
      : 'Select an element to rank locator candidates.';
    return;
  }
  suggestions.forEach((suggestion, index) => {
    const row = document.createElement('div');
    row.className = 'suggestion-row';
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'suggestion';
    button.title = (suggestion.notes || []).join('; ');
    const rank = document.createElement('span');
    rank.className = 'score';
    rank.textContent = String(index + 1).padStart(2, '0');
    button.appendChild(rank);
    const code = document.createElement('code');
    code.textContent = suggestion.locator;
    button.appendChild(code);
    const score = document.createElement('span');
    score.className = 'score ' + (suggestion.stable ? 'stable' : 'fragile');
    score.textContent = suggestion.score + ' · ' + (suggestion.stable ? 'stable' : 'fragile');
    button.appendChild(score);
    button.addEventListener('click', () => {
      byId('locator-input').value = suggestion.locator;
      setComposerLocator(suggestion.locator, true);
      resolveLocator(suggestion.locator, { reveal: true });
    });
    row.appendChild(button);
    row.appendChild(makeButton('Copy', () => copyText(suggestion.locator, 'Locator'),
      'button button-secondary small copy'));
    container.appendChild(row);
  });
}

// ---------------------------------------------------------------------------
// Overlay and pointer selection
// ---------------------------------------------------------------------------

function drawOverlay() {
  const image = byId('screenshot');
  const canvas = byId('overlay');
  const snapshot = state.snapshot;
  if (!snapshot || !image.complete || !image.naturalWidth) {
    canvas.width = 1;
    canvas.height = 1;
    return;
  }
  const rect = image.getBoundingClientRect();
  if (rect.width < 1 || rect.height < 1) return;
  const ratio = window.devicePixelRatio || 1;
  canvas.width = Math.max(1, Math.round(rect.width * ratio));
  canvas.height = Math.max(1, Math.round(rect.height * ratio));
  canvas.style.width = rect.width + 'px';
  canvas.style.height = rect.height + 'px';
  const context = canvas.getContext('2d');
  if (!context) return;
  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  context.clearRect(0, 0, rect.width, rect.height);
  const screen = snapshot.screen || {};
  const scaleX = rect.width / (screen.logical_w || 1);
  const scaleY = rect.height / (screen.logical_h || 1);
  const drawNode = (node, color, width, dashed) => {
    if (!node || !node.bounds) return;
    const bounds = node.bounds;
    context.save();
    context.strokeStyle = color;
    context.lineWidth = width;
    if (dashed) context.setLineDash([4, 3]);
    context.strokeRect(
      bounds.x * scaleX,
      bounds.y * scaleY,
      Math.max(1, bounds.w * scaleX),
      Math.max(1, bounds.h * scaleY)
    );
    context.restore();
  };
  if (!Array.isArray(snapshot.nodes)) return;
  for (const node of snapshot.nodes) {
    if (state.matchIds.has(node.id)) drawNode(node, '#f2c14e', 1.5);
  }
  for (const node of snapshot.nodes) {
    if (node.state && node.state.focused) drawNode(node, '#c792ea', 1.5);
    if (node.scroll) {
      drawNode(node, '#8d9ab0', 1, true);
      drawScrollBadge(context, node, scaleX, scaleY);
    }
  }
  const hover = findNode(state.hoverId);
  if (hover) drawNode(hover, '#5cc8ff', 1.5);
  const selected = findNode(state.selectedId);
  if (selected) {
    drawNode(selected, '#57d38c', 2.5);
    if (selected.bounds) {
      const label = (selected.role || 'generic') + ' ' +
        (selected.name || selected.text || '').slice(0, 48);
      context.font = '11px "Segoe UI", system-ui, sans-serif';
      const metrics = context.measureText(label);
      const x = Math.max(0, selected.bounds.x * scaleX);
      const y = Math.max(14, selected.bounds.y * scaleY - 4);
      context.fillStyle = 'rgba(10, 14, 20, 0.85)';
      context.fillRect(x, y - 13, metrics.width + 8, 16);
      context.fillStyle = '#57d38c';
      context.fillText(label, x + 4, y - 1);
    }
  }
  const visual = state.visualRect;
  if (visual) {
    const left = Math.min(visual.start.x, visual.last.x) * scaleX;
    const top = Math.min(visual.start.y, visual.last.y) * scaleY;
    const width = Math.abs(visual.last.x - visual.start.x) * scaleX;
    const height = Math.abs(visual.last.y - visual.start.y) * scaleY;
    context.save();
    context.fillStyle = 'rgba(242, 193, 78, 0.14)';
    context.fillRect(left, top, Math.max(1, width), Math.max(1, height));
    context.strokeStyle = '#f2c14e';
    context.lineWidth = 1.5;
    context.setLineDash([6, 4]);
    context.strokeRect(left, top, Math.max(1, width), Math.max(1, height));
    context.restore();
  }
}

function drawScrollBadge(context, node, scaleX, scaleY) {
  if (!node.bounds) return;
  const x = Math.max(0, node.bounds.x * scaleX + 2);
  const y = Math.max(10, node.bounds.y * scaleY + 10);
  context.save();
  context.font = '10px "Segoe UI", system-ui, sans-serif';
  context.fillStyle = 'rgba(10, 14, 20, 0.75)';
  context.fillRect(x - 2, y - 9, 38, 12);
  context.fillStyle = '#8d9ab0';
  context.fillText(node.scroll && node.scroll.axis === 'horizontal' ? '↔ scroll' : '↕ scroll', x, y);
  context.restore();
}

function stagePoint(event) {
  const image = byId('screenshot');
  const rect = image.getBoundingClientRect();
  if (rect.width < 1 || rect.height < 1 || !state.snapshot) return null;
  const screen = state.snapshot.screen || {};
  return {
    x: (event.clientX - rect.left) / rect.width * (screen.logical_w || 1),
    y: (event.clientY - rect.top) / rect.height * (screen.logical_h || 1),
  };
}

function contains(bounds, x, y) {
  return Boolean(bounds) && x >= bounds.x && y >= bounds.y &&
    x <= bounds.x + bounds.w && y <= bounds.y + bounds.h;
}

function area(node) {
  return node.bounds ? Math.max(1, node.bounds.w * node.bounds.h) : Number.MAX_VALUE;
}

function nodesAt(point) {
  if (!state.snapshot || !Array.isArray(state.snapshot.nodes)) return [];
  return state.snapshot.nodes
    .filter((node) => node.visible_fraction > 0 && contains(node.bounds, point.x, point.y))
    .sort((left, right) => area(left) - area(right));
}

function stagePointerDown(event) {
  if (event.button !== undefined && event.button !== 0) return;
  const point = stagePoint(event);
  if (!point) return;
  state.drag = {
    start: point,
    last: point,
    startX: event.clientX,
    startY: event.clientY,
    pointerId: event.pointerId,
    moved: false,
    visual: state.visualMode,
  };
  if (state.visualMode) {
    state.visualRect = { start: point, last: point };
    drawOverlay();
  }
  const stage = byId('stage');
  if (stage.setPointerCapture) {
    try {
      stage.setPointerCapture(event.pointerId);
    } catch (error) {
      // Pointer capture is a nicety; dragging still works inside the stage.
    }
  }
  stage.classList.add('dragging');
}

function stagePointerMove(event) {
  const drag = state.drag;
  if (drag && drag.pointerId === event.pointerId) {
    const point = stagePoint(event);
    if (point) {
      drag.last = point;
      if (drag.visual) {
        state.visualRect = { start: drag.start, last: point };
        drawOverlay();
        return;
      }
      if (Math.abs(event.clientX - drag.startX) + Math.abs(event.clientY - drag.startY) > 10) {
        drag.moved = true;
      }
    }
    return;
  }
  if (state.hoverFrame) return;
  state.hoverFrame = window.requestAnimationFrame(() => {
    state.hoverFrame = 0;
    const point = stagePoint(event);
    if (!point) return;
    const candidates = nodesAt(point);
    setHover(candidates.length ? candidates[0].id : 0);
  });
}

async function stagePointerUp(event) {
  const drag = state.drag;
  if (!drag || drag.pointerId !== event.pointerId) return;
  state.drag = null;
  byId('stage').classList.remove('dragging');
  const point = stagePoint(event) || drag.last || drag.start;
  if (drag.visual) {
    state.visualRect = { start: drag.start, last: point };
    await createVisualRegion(drag.start, point);
    return;
  }
  if (drag.moved) {
    await sendSwipe(drag.start.x, drag.start.y, drag.last.x, drag.last.y, 0);
    return;
  }
  const candidates = nodesAt(point);
  if (!candidates.length) {
    if (state.snapshot && Array.isArray(state.snapshot.nodes) &&
        state.snapshot.nodes.length > 0 && state.hasFrame) {
      setVisualMode(true, { silent: true });
      toast('No accessibility node at that point. Region select is on; drag to select the visual element.');
    }
    return;
  }
  let node = candidates[0];
  if (event.altKey || event.metaKey) {
    const index = candidates.findIndex((candidate) => candidate.id === state.selectedId);
    node = candidates[(index + 1) % candidates.length];
  }
  selectNode(node.id);
}

async function createVisualRegion(start, end) {
  const x = Math.min(start.x, end.x);
  const y = Math.min(start.y, end.y);
  const w = Math.abs(end.x - start.x);
  const h = Math.abs(end.y - start.y);
  if (w < 3 || h < 3) {
    state.visualRect = null;
    drawOverlay();
    toast('Drag a larger region on the screenshot.', true);
    return;
  }
  try {
    const data = await api('/api/visual/region', { body: { x, y, w, h } });
    state.visualLocator = data.locator;
    byId('locator-input').value = data.locator;
    const result = byId('locator-result');
    const parts = ['Visual region', data.locator, 'fragile'];
    if (data.clamped) parts.push('clamped to screen');
    if (data.tree_available) {
      parts.push('a tree-based locator exists; prefer it');
    } else {
      parts.push('no addressable tree');
    }
    if (typeof data.matches === 'number') {
      parts.push(data.matches === 1 ? 'overlaps 1 node' :
        (data.matches === 0 ? 'no current node overlaps' : 'overlaps ' + data.matches + ' nodes'));
    }
    result.className = 'result warn';
    result.textContent = parts.join(' · ');
    updateVisualBanner();
    drawOverlay();
    toast('Region locator ' + data.locator + ' selected (fragile).');
  } catch (error) {
    state.visualRect = null;
    drawOverlay();
    toast(error.message, true);
  }
}

function stageWheel(event) {
  if (!state.status || !state.status.attached || state.frozen) return;
  if (state.status.lease && state.status.lease.mode === 'readonly') return;
  event.preventDefault();
  const now = Date.now();
  if (now - state.wheelAt < 120) return;
  state.wheelAt = now;
  const direction = Math.abs(event.deltaY) >= Math.abs(event.deltaX)
    ? (event.deltaY > 0 ? 'down' : 'up')
    : (event.deltaX > 0 ? 'right' : 'left');
  sendScroll(direction, 1);
}

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------

function populateKeys(keys) {
  const select = byId('key-select');
  const previous = select.value;
  clear(select);
  for (const key of keys) {
    const option = document.createElement('option');
    option.value = key;
    option.textContent = key;
    select.appendChild(option);
  }
  if (previous && keys.includes(previous)) select.value = previous;
  if (!select.value && select.options.length > 0) select.value = 'ok';
}

async function sendInput(body, label) {
  if (!state.status || !state.status.attached) {
    toast('Attach a device first.', true);
    return null;
  }
  if (state.frozen) {
    toast('Unfreeze to interact with the device.', true);
    return null;
  }
  if (state.status.lease && state.status.lease.mode === 'readonly') {
    toast('Read-only while a run owns the device; input will resume when it finishes.', true);
    return null;
  }
  try {
    const data = await api('/api/input', { body });
    setInputStatus((label || body.kind) + ' · rev ' + data.rev);
    if (data.status) applyStatus(data.status);
    await refreshSnapshot();
    loadScreenshot();
    return data;
  } catch (error) {
    setInputStatus((label || body.kind) + ' failed', true);
    toast(error.message, true);
    return null;
  }
}

function selectionRef() {
  if (!state.selectedId || state.selectionStale) return 0;
  return state.selectedId;
}

async function tapSelected() {
  if (!state.selectedId) {
    toast('Select an element in the tree or on the screenshot first.', true);
    return;
  }
  if (state.selectionStale) {
    toast('The selected node is stale; refresh the snapshot first.', true);
    return;
  }
  if (state.selectionOffscreen) {
    toast('The selected node is outside the viewport; scroll to reveal it first.', true);
    return;
  }
  await sendInput({ kind: 'tap', ref: 'e' + state.selectedId }, 'tap');
}

async function sendScroll(direction, count) {
  const body = { kind: 'scroll', direction, count: count || 1 };
  const ref = selectionRef();
  if (ref) body.ref = 'e' + ref;
  await sendInput(body, 'scroll ' + direction);
}

async function sendKey(name) {
  await sendInput({ kind: 'key', key: name }, 'key ' + name);
}

async function sendType() {
  const input = byId('type-text');
  const text = input.value;
  if (!text) {
    toast('Enter text to type.', true);
    return;
  }
  const body = { kind: 'type', text };
  const ref = selectionRef();
  if (ref) body.ref = 'e' + ref;
  const result = await sendInput(body, 'type');
  if (result) input.value = '';
}

async function sendSwipe(x1, y1, x2, y2, durationMs) {
  const body = {
    kind: 'swipe',
    x: x1,
    y: y1,
    end_x: x2,
    end_y: y2,
    duration_ms: durationMs || 0,
  };
  await sendInput(body, 'swipe');
}

// ---------------------------------------------------------------------------
// Locators
// ---------------------------------------------------------------------------

function parseRef(value) {
  if (typeof value === 'number') return value;
  const text = String(value || '').trim();
  const digits = text.startsWith('e') ? text.slice(1) : text;
  const id = Number(digits);
  return Number.isFinite(id) ? id : 0;
}

function looksLikeLocator(value) {
  const text = String(value || '').trim();
  if (!text) return false;
  if (text === 'focused') return true;
  if (text.includes('>>') || text.includes('within(')) return true;
  return /(^|\s)(role|text|name|testid|id|css|xpath|region|state|index|nth|level|value)\s*=/i.test(text);
}

function applyMatches(data) {
  state.matchIds = new Set((data.matches || []).map((match) => parseRef(match.id)));
  state.matchSource = 'panel';
}

async function resolveLocator(locator, options) {
  const settings = options || {};
  const value = (locator === undefined ? byId('locator-input').value : locator).trim();
  if (!value) {
    toast('Enter a locator first.', true);
    return null;
  }
  try {
    const data = await api('/api/locator/resolve', { body: { locator: value } });
    applyMatches(data);
    renderLocatorResult(data);
    if (settings.reveal && data.unique && data.matches && data.matches.length === 1) {
      selectNode(parseRef(data.matches[0].id), { reveal: true });
    }
    renderTree();
    drawOverlay();
    return data;
  } catch (error) {
    state.matchIds.clear();
    renderTree();
    drawOverlay();
    const result = byId('locator-result');
    result.className = 'result error';
    result.textContent = error.message;
    if (!settings.quiet) toast(error.message, true);
    return null;
  }
}

async function verifyLocator() {
  const value = byId('locator-input').value.trim();
  if (!value) {
    toast('Enter a locator first.', true);
    return;
  }
  try {
    const data = await api('/api/locator/verify', { body: { locator: value } });
    applyMatches(data);
    renderTree();
    drawOverlay();
    renderVerifyResult(data);
  } catch (error) {
    byId('locator-result').className = 'result error';
    byId('locator-result').textContent = error.message;
  }
}

function renderResultSummary(container, chips) {
  const summary = document.createElement('div');
  summary.className = 'result-summary';
  for (const [label, tone] of chips) {
    const chip = document.createElement('span');
    chip.className = 'result-chip' + (tone ? ' ' + tone : '');
    chip.textContent = label;
    summary.appendChild(chip);
  }
  container.appendChild(summary);
}

function renderMatchList(container, matches) {
  if (!matches || !matches.length) return;
  const list = document.createElement('div');
  list.className = 'match-list';
  for (const match of matches || []) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'match-link';
    const ref = document.createElement('span');
    ref.className = 'ref';
    const rawRef = String(match.id);
    ref.textContent = rawRef.startsWith('e') ? rawRef : 'e' + rawRef;
    button.appendChild(ref);
    const role = document.createElement('span');
    role.className = 'role';
    role.textContent = match.role || 'node';
    button.appendChild(role);
    const name = document.createElement('span');
    name.className = 'name';
    name.textContent = (match.name || '') + (match.visible ? '' : ' · offscreen');
    button.appendChild(name);
    button.addEventListener('click', () => selectNode(parseRef(match.id), { reveal: true }));
    list.appendChild(button);
  }
  container.appendChild(list);
}

function renderLocatorResult(data) {
  const result = byId('locator-result');
  const count = data.count || 0;
  result.className = 'result ' + (data.unique ? 'ok' : (count ? 'warn' : 'error'));
  clear(result);
  renderResultSummary(result, [
    [count + (count === 1 ? ' match' : ' matches'), count ? '' : 'warn'],
    [data.unique ? 'unique' : 'not unique', data.unique ? 'good' : 'warn'],
  ]);
  renderMatchList(result, data.matches);
}

function renderVerifyResult(data) {
  const result = byId('locator-result');
  const tone = data.stable ? 'ok' : (data.count ? 'warn' : 'error');
  result.className = 'result ' + tone;
  clear(result);
  renderResultSummary(result, [
    ['count ' + data.count, ''],
    [data.unique ? 'unique' : 'not unique', data.unique ? 'good' : 'warn'],
    [data.visible ? 'visible' : 'hidden', data.visible ? 'good' : 'warn'],
    [data.stable ? 'stable' : 'unstable', data.stable ? 'good' : 'warn'],
  ]);
  renderMatchList(result, data.matches);
}

// ---------------------------------------------------------------------------
// Tree filter (substring or locator)
// ---------------------------------------------------------------------------

function onFilterInput(event) {
  state.filter = event.target.value;
  syncTreeFilterClear();
  clearTimeout(state.filterTimer);
  state.filterTimer = setTimeout(runFilter, FILTER_DEBOUNCE_MS);
}

function syncTreeFilterClear() {
  const button = byId('tree-filter-clear');
  if (button) button.hidden = !byId('tree-filter').value;
}

function clearTreeFilter() {
  byId('tree-filter').value = '';
  state.filter = '';
  state.locatorFilter = null;
  if (state.matchSource === 'tree') {
    state.matchIds.clear();
    state.matchSource = '';
  }
  syncTreeFilterClear();
  buildRows();
  renderTree();
  drawOverlay();
}

async function runFilter() {
  const value = state.filter.trim();
  const seq = state.filterSeq + 1;
  state.filterSeq = seq;
  if (!looksLikeLocator(value)) {
    state.locatorFilter = null;
    if (state.matchSource === 'tree') {
      state.matchIds.clear();
      state.matchSource = '';
      drawOverlay();
    }
    buildRows();
    renderTree();
    return;
  }
  try {
    const data = await api('/api/locator/resolve', { body: { locator: value } });
    if (seq !== state.filterSeq) return;
    state.locatorFilter = {
      ids: new Set((data.matches || []).map((match) => parseRef(match.id))),
      count: data.count,
      rev: data.rev,
    };
    state.matchIds = new Set(state.locatorFilter.ids);
    state.matchSource = 'tree';
    buildRows();
    renderTree();
    drawOverlay();
  } catch (error) {
    if (seq !== state.filterSeq) return;
    state.locatorFilter = null;
    if (state.matchSource === 'tree') {
      state.matchIds.clear();
      state.matchSource = '';
    }
    buildRows();
    renderTree();
    drawOverlay();
    const count = byId('tree-count');
    count.textContent = 'invalid locator: ' + error.message;
    count.classList.add('error');
  }
}

function clearMatches() {
  state.matchIds.clear();
  state.matchSource = '';
  state.locatorFilter = null;
  byId('locator-result').textContent = '';
  byId('tree-filter').value = '';
  state.filter = '';
  syncTreeFilterClear();
  buildRows();
  renderTree();
  drawOverlay();
}

// ---------------------------------------------------------------------------
// Scene authoring
// ---------------------------------------------------------------------------

const SCENE_PLATFORMS = ['android', 'androidtv', 'ios', 'tvos', 'tizen', 'webos', 'web'];

function platformKey(value) {
  const key = String(value || '').toLowerCase();
  if (key === 'tizenos') return 'tizen';
  return key;
}

function platformOfSelection() {
  return (state.status && state.status.platform) || undefined;
}

// The committed scene is the source of truth for the composer. A pending
// preview is shown in the table, but it must not silently become the target of
// the next edit.
function sceneDocument() {
  return state.edit || state.scene;
}

function sceneColumns() {
  const columns = (state.scene && state.scene.columns) || [];
  return columns.filter((column) => Boolean(column.platform));
}

function scenePieces() {
  const pieces = state.scene && state.scene.scene && state.scene.scene.pieces;
  return Array.isArray(pieces) ? pieces : [];
}

function findSceneColumn(name) {
  return sceneColumns().find((column) => column.name === name) || null;
}

function findScenePiece(name) {
  return scenePieces().find((piece) => piece.name === name) || null;
}

function selectorFor(piece, platform) {
  if (!piece || !platform) return '';
  const key = platformKey(platform);
  const selector = (piece.selectors || []).find((candidate) => platformKey(candidate.key) === key);
  return selector ? selector.raw : '';
}

function nodeSeedName(node) {
  const seed = (node && (node.name || node.text || node.test_id || node.role)) || 'Element';
  return String(seed).replace(/[^A-Za-z0-9 _.-]/g, '').trim() || 'Element';
}

function nodeSelectionLabel(node) {
  if (!node) return '';
  const role = node.role || 'node';
  const name = node.name || node.text || node.value || '';
  const ref = node.ref || ('e' + node.id);
  return role + (name ? ' "' + name + '"' : '') + ' · ' + ref;
}

function verificationSummary(verification) {
  if (!verification || verification.status === 'not_applicable') return '';
  if (verification.status === 'unavailable') {
    return 'locator verification: unavailable (no live snapshot)';
  }
  const parts = (verification.checks || []).map((check) => {
    const cell = check.row + '/' + check.column;
    if (typeof check.count !== 'number') return cell + ': ' + (check.error || 'invalid locator');
    return cell + ': ' + check.count + (check.count === 1 ? ' match' : ' matches');
  });
  const label = verification.status === 'verified'
    ? 'verified'
    : verification.status === 'warning' ? 'warning' : 'invalid';
  return 'locator verification: ' + label + (parts.length ? ' · ' + parts.join('; ') : '');
}

function applySceneEvent(data) {
  if (!data || data.kind !== 'scene' || data.event !== 'changed') return;
  if (!state.scene || String(state.scene.path) !== String(data.path)) return;
  const previous = state.scene.revision || null;
  if (data.revision && previous === data.revision) return;
  if (state.edit) {
    state.sceneStale = { expected: previous, actual: data.revision || null, at: data.at };
    renderScene();
    toast('The scene changed on disk. Reload it before committing the preview.', true);
    return;
  }
  if (!data.revision) {
    state.sceneStale = { expected: previous, actual: null, at: data.at };
    renderScene();
    toast('The scene was deleted or is unreadable on disk.', true);
    return;
  }
  openScene(data.path).then((opened) => {
    if (opened) toast('The scene changed on disk and was reloaded.');
  });
}

function composerState() {
  return state.composer;
}

function cancelComposerWork() {
  const composer = composerState();
  composer.requestSeq += 1;
  composer.busy = false;
  clearTimeout(composer.locatorTimer);
}

function setInputValue(input, value) {
  if (!input || document.activeElement === input) return;
  if (input.value !== value) input.value = value;
}

function setComposerMessage(text, tone) {
  const composer = composerState();
  composer.message = text || '';
  composer.messageTone = tone || '';
  renderComposerMessage();
}

function invalidateComposerPreview() {
  cancelComposerWork();
  if (!state.edit) return;
  state.edit = null;
  state.pendingOp = null;
  state.verification = null;
  state.composer.lastOp = null;
}

function bestSuggestionLocator() {
  return state.suggestions.length ? state.suggestions[0].locator : '';
}

function composerPlatform() {
  return platformOfSelection() || state.composer.platform || '';
}

function autoColumnName() {
  const platform = composerPlatform();
  if (!platform) return '';
  const matches = sceneColumns()
    .filter((column) => platformKey(column.platform) === platformKey(platform));
  return matches.length === 1 ? matches[0].name : '';
}

function composerCellValue() {
  const composer = composerState();
  const piece = findScenePiece(composer.row);
  const column = findSceneColumn(composer.column);
  return piece && column ? selectorFor(piece, column.platform) : '';
}

// Called after every snapshot. It reseeds the composer only when the selected
// node actually changes, so a live snapshot cannot overwrite what the user is
// typing.
function syncComposerSelection() {
  const composer = composerState();
  if (!composer) return;
  const node = state.selectedNode;
  const id = node ? node.id : 0;
  const key = node ? [node.id, node.role, node.name, node.text].join('|') : '';
  if (id === composer.selectionId && key === composer.selectionKey) return;
  const changed = id !== composer.selectionId;
  composer.selectionId = id;
  composer.selectionKey = key;
  composer.selectionLabel = nodeSelectionLabel(node);
  if (changed) {
    cancelComposerWork();
    state.edit = null;
    state.pendingOp = null;
    state.verification = null;
    composer.lastOp = null;
    composer.prompt = null;
    composer.message = '';
    composer.messageTone = '';
    if (composer.rowMode === 'new') {
      composer.row = node ? nodeSeedName(node) : '';
      composer.rowTouched = false;
    }
    composer.locatorTouched = false;
    composer.locator = bestSuggestionLocator();
    composer.locatorInfo = null;
  }
  if (!composer.platformTouched && platformOfSelection()) {
    composer.platform = platformOfSelection();
  }
  if (!composer.columnTouched || !findSceneColumn(composer.column)) {
    composer.column = autoColumnName();
    composer.columnTouched = false;
  }
  if (composer.rowMode === 'existing' && composer.row && !findScenePiece(composer.row)) {
    composer.row = '';
    composer.rowTouched = false;
  }
  renderComposer();
  if (composer.locator) scheduleComposerResolve();
}

function applyComposerSuggestions(suggestions) {
  const composer = composerState();
  if (!composer || composer.selectionId !== state.selectedId) return;
  if (!composer.locatorTouched) {
    composer.locator = suggestions.length ? suggestions[0].locator : '';
    composer.locatorInfo = null;
    setInputValue(byId('composer-locator'), composer.locator);
  }
  renderComposerSuggestions();
  renderComposerLocatorState();
  renderComposerActions();
  if (composer.locator) scheduleComposerResolve();
}

function setComposerLocator(value, touched) {
  const composer = composerState();
  composer.locator = value;
  composer.locatorTouched = Boolean(touched);
  composer.locatorInfo = null;
  composer.prompt = null;
  invalidateComposerPreview();
  renderComposer();
  if (composer.locator) scheduleComposerResolve();
}

function onComposerLocatorInput(event) {
  const composer = composerState();
  composer.locator = event.target.value;
  composer.locatorTouched = true;
  composer.locatorInfo = null;
  composer.prompt = null;
  invalidateComposerPreview();
  renderComposerLocatorState();
  renderComposerActions();
  scheduleComposerResolve();
}

function scheduleComposerResolve() {
  const composer = composerState();
  clearTimeout(composer.locatorTimer);
  const locator = composer.locator.trim();
  if (!locator) {
    composer.locatorInfo = null;
    renderComposerLocatorState();
    return;
  }
  const seq = composer.locatorSeq + 1;
  composer.locatorSeq = seq;
  composer.locatorTimer = setTimeout(async () => {
    try {
      const data = await api('/api/locator/resolve?locator=' + encodeURIComponent(locator));
      if (seq !== composer.locatorSeq) return;
      composer.locatorInfo = { count: data.count, unique: data.unique };
    } catch (error) {
      if (seq !== composer.locatorSeq) return;
      composer.locatorInfo = { error: error.message };
    }
    renderComposerLocatorState();
    renderComposerActions();
  }, 260);
}

function renderComposerLocatorState() {
  const element = byId('composer-locator-state');
  if (!element) return;
  const composer = composerState();
  clear(element);
  element.className = 'result';
  if (!composer.locator.trim()) {
    element.textContent = 'Pick a candidate or type a locator.';
    return;
  }
  const info = composer.locatorInfo;
  if (!info) {
    element.textContent = 'Checking the live snapshot…';
    return;
  }
  if (info.error) {
    element.textContent = 'Live match check unavailable: ' + info.error;
    element.classList.add('warn');
    return;
  }
  if (!info.count) {
    element.textContent = '0 matches in the current snapshot.';
    element.classList.add('warn');
    return;
  }
  if (info.count === 1) {
    element.textContent = '1 match · unique';
    element.classList.add('ok');
    return;
  }
  element.textContent = info.count + ' matches · not unique';
  element.classList.add('warn');
}

function renderComposerSuggestions() {
  const container = byId('composer-suggestions');
  if (!container) return;
  clear(container);
  const suggestions = state.suggestions || [];
  if (!suggestions.length) {
    if (state.selectedId) container.textContent = 'No ranked candidates for this element.';
    return;
  }
  for (const suggestion of suggestions.slice(0, 5)) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'composer-suggestion';
    button.title = (suggestion.notes || []).join('; ');
    const code = document.createElement('code');
    code.textContent = suggestion.locator;
    button.appendChild(code);
    const badge = document.createElement('span');
    badge.className = 'score' + (suggestion.stable ? ' stable' : ' fragile');
    badge.textContent = suggestion.score + ' · ' + (suggestion.stable ? 'stable' : 'fragile');
    button.appendChild(badge);
    button.addEventListener('click', () => setComposerLocator(suggestion.locator, true));
    container.appendChild(button);
  }
}

function renderComposerRows() {
  const container = byId('composer-rows');
  if (!container) return;
  const composer = composerState();
  if (composer.rowMode !== 'existing') return;
  clear(container);
  const filter = composer.existingFilter.trim().toLowerCase();
  const all = scenePieces();
  const pieces = all
    .filter((piece) => !filter || piece.name.toLowerCase().includes(filter))
    .slice(0, 80);
  if (!pieces.length) {
    container.textContent = all.length ? 'No matching pieces.' : 'No pieces in this scene yet.';
    return;
  }
  const column = findSceneColumn(composer.column);
  for (const piece of pieces) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'composer-row' + (piece.name === composer.row ? ' is-active' : '');
    button.setAttribute('role', 'option');
    button.setAttribute('aria-selected', piece.name === composer.row ? 'true' : 'false');
    const name = document.createElement('span');
    name.className = 'composer-row-name';
    name.textContent = piece.name;
    button.appendChild(name);
    const meta = document.createElement('span');
    meta.className = 'composer-row-meta';
    const raw = column ? selectorFor(piece, column.platform) : '';
    meta.textContent = '#' + (piece.index || 0) + (column ? (raw ? ' · filled' : ' · empty') : '');
    button.appendChild(meta);
    button.addEventListener('click', () => selectComposerRow(piece.name));
    container.appendChild(button);
  }
}

function selectComposerRow(name) {
  const composer = composerState();
  composer.row = name;
  composer.rowTouched = true;
  composer.prompt = null;
  const piece = findScenePiece(name);
  const column = findSceneColumn(composer.column);
  const raw = piece && column ? selectorFor(piece, column.platform) : '';
  if (raw) {
    composer.locator = raw;
    composer.locatorTouched = true;
  } else if (!composer.locatorTouched) {
    composer.locator = bestSuggestionLocator();
  }
  invalidateComposerPreview();
  renderComposer();
  if (composer.locator) scheduleComposerResolve();
}

function setComposerRowMode(mode) {
  const composer = composerState();
  if (composer.rowMode === mode) return;
  composer.rowMode = mode;
  composer.prompt = null;
  invalidateComposerPreview();
  if (mode === 'existing') {
    if (!findScenePiece(composer.row)) {
      composer.row = '';
      composer.rowTouched = false;
    }
  } else {
    composer.row = state.selectedNode ? nodeSeedName(state.selectedNode) : '';
    composer.rowTouched = false;
  }
  renderComposer();
}

function selectComposerCell(row, column, raw) {
  const composer = composerState();
  composer.rowMode = 'existing';
  composer.row = row;
  composer.rowTouched = true;
  composer.column = column;
  composer.columnTouched = true;
  composer.prompt = null;
  if (raw) {
    composer.locator = raw;
    composer.locatorTouched = true;
  }
  invalidateComposerPreview();
  renderComposer();
  if (composer.locator) scheduleComposerResolve();
}

function renderComposerColumns() {
  const container = byId('composer-columns');
  if (!container) return;
  clear(container);
  const composer = composerState();
  const columns = sceneColumns();
  const active = findSceneColumn(composer.column);
  if (columns.length) {
    const chips = document.createElement('div');
    chips.className = 'column-chips';
    for (const column of columns) {
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'column-chip' + (column.name === composer.column ? ' is-active' : '');
      chip.textContent = column.name;
      chip.title = column.platform || '';
      chip.setAttribute('aria-pressed', column.name === composer.column ? 'true' : 'false');
      chip.addEventListener('click', () => {
        composer.column = column.name;
        composer.columnTouched = true;
        composer.prompt = null;
        invalidateComposerPreview();
        renderComposer();
        if (composer.locator) scheduleComposerResolve();
      });
      chips.appendChild(chip);
    }
    container.appendChild(chips);
  }

  if (!platformOfSelection()) {
    const select = document.createElement('select');
    select.id = 'composer-platform';
    select.setAttribute('aria-label', 'Platform for column resolution');
    const blank = document.createElement('option');
    blank.value = '';
    blank.textContent = 'Choose a platform';
    select.appendChild(blank);
    for (const value of SCENE_PLATFORMS) {
      const option = document.createElement('option');
      option.value = value;
      option.textContent = value;
      select.appendChild(option);
    }
    select.value = composer.platform || '';
    select.addEventListener('change', () => {
      composer.platform = select.value;
      composer.platformTouched = true;
      composer.prompt = null;
      invalidateComposerPreview();
      if (!composer.columnTouched) composer.column = autoColumnName();
      renderComposer();
    });
    container.appendChild(select);
  }

  const platform = composerPlatform();
  const matches = platform
    ? columns.filter((column) => platformKey(column.platform) === platformKey(platform))
    : [];
  const hint = document.createElement('div');
  hint.className = 'composer-column-hint muted';
  if (!columns.length) {
    hint.textContent = 'This scene has no platform columns yet.';
  } else if (platform && !matches.length) {
    hint.textContent = 'No ' + platform + ' column in this scene.';
  } else if (matches.length > 1 && !active) {
    hint.textContent = 'Several ' + platform + ' columns; choose one.';
  } else if (active) {
    hint.textContent = 'Writing to ' + active.name + ' (' + active.platform + ').';
  } else if (composer.column) {
    hint.textContent = 'Writing to ' + composer.column + '.';
  } else {
    hint.textContent = 'Choose the target column.';
  }
  container.appendChild(hint);

  if (platform && !matches.length) {
    const add = document.createElement('button');
    add.type = 'button';
    add.className = 'button button-secondary small';
    add.textContent = 'Add ' + platform + ' column';
    add.addEventListener('click', () => previewScene({ kind: 'add_column', platform }));
    container.appendChild(add);
  }
}

function renderComposerRowState() {
  const element = byId('composer-row-state');
  if (!element) return;
  const composer = composerState();
  if (composer.rowMode === 'new') {
    element.textContent = composer.row ? 'Creates a new piece row.' : 'Name the new piece.';
  } else if (composer.row) {
    element.textContent = composerCellValue()
      ? 'Replaces the locator in an existing row.'
      : 'Fills an empty cell in an existing row.';
  } else {
    element.textContent = 'Choose an existing piece.';
  }
  const columnState = byId('composer-column-state');
  if (!columnState) return;
  const active = findSceneColumn(composer.column);
  if (active) {
    columnState.textContent = 'Auto-filled for ' + (active.platform || 'the scene') + '.';
  } else if (composerPlatform()) {
    columnState.textContent = 'No matching column yet.';
  } else {
    columnState.textContent = 'Choose a platform or column.';
  }
}

function renderComposerActions() {
  const preview = byId('composer-preview');
  if (!preview) return;
  const commit = byId('composer-commit');
  const discard = byId('composer-discard');
  const composer = composerState();
  const editing = Boolean(state.edit);
  preview.hidden = editing;
  commit.hidden = !editing;
  discard.hidden = !editing;
  const hasLocator = Boolean(composer.locator.trim());
  const hasRow = composer.rowMode === 'new'
    ? Boolean(composer.row.trim())
    : Boolean(findScenePiece(composer.row));
  const hasColumn = Boolean(findSceneColumn(composer.column));
  preview.disabled = !hasLocator || !hasRow || !hasColumn || composer.busy ||
    Boolean(composer.prompt);
  preview.textContent = composer.rowMode === 'new'
    ? 'Preview new row'
    : (composerCellValue() ? 'Preview replacement' : 'Preview fill');
  commit.disabled = !editing || state.edit.has_errors || composer.busy;
  commit.textContent = 'Commit';
}

function opSummary(op) {
  if (!op) return 'Scene edit';
  if (op.kind === 'add_element') return 'Add new row "' + op.row + '"';
  if (op.kind === 'fill_cell') return 'Fill "' + op.row + '" / "' + op.column + '"';
  if (op.kind === 'replace_cell') return 'Replace "' + op.row + '" / "' + op.column + '"';
  if (op.kind === 'rename_row') return 'Rename "' + op.row + '" to "' + op.new_name + '"';
  if (op.kind === 'remove_row') return 'Remove row "' + op.row + '"';
  if (op.kind === 'add_column') return 'Add column for ' + op.platform;
  return op.kind;
}

function renderComposerDiff() {
  const box = byId('composer-diff');
  if (!box) return;
  if (!state.edit) {
    box.hidden = true;
    clear(box);
    return;
  }
  box.hidden = false;
  clear(box);
  const head = document.createElement('div');
  head.className = 'composer-diff-head';
  const summary = opSummary(state.composer.lastOp);
  head.textContent = summary + ' · preview ' + String(state.edit.revision || '').slice(0, 12) +
    (state.edit.has_errors ? ' · diagnostics: ' + (state.edit.diagnostics || []).join('; ') : '');
  box.appendChild(head);
  const pre = document.createElement('pre');
  for (const line of String(state.edit.diff || '(no textual diff)').split('\n')) {
    const span = document.createElement('div');
    span.textContent = line;
    if (line.startsWith('+') && !line.startsWith('+++')) span.className = 'diff-add';
    else if (line.startsWith('-') && !line.startsWith('---')) span.className = 'diff-del';
    pre.appendChild(span);
  }
  box.appendChild(pre);
}

function renderComposerMessage() {
  const element = byId('composer-message');
  if (!element) return;
  const composer = composerState();
  clear(element);
  element.className = 'result' + (composer.messageTone ? ' ' + composer.messageTone : '');
  if (composer.message) {
    const text = document.createElement('div');
    text.textContent = composer.message;
    element.appendChild(text);
  }
  const prompt = composer.prompt;
  if (!prompt) return;
  const row = document.createElement('div');
  row.className = 'row';
  if (prompt.kind === 'replace') {
    row.appendChild(makeButton('Preview replacement', () => {
      composer.prompt = null;
      previewScene(Object.assign({}, prompt.op, { confirm: true }));
    }, 'button button-primary'));
    row.appendChild(makeButton('Cancel', () => {
      composer.prompt = null;
      composer.message = '';
      composer.messageTone = '';
      renderComposer();
    }, 'button button-secondary'));
  } else if (prompt.kind === 'reload') {
    row.appendChild(makeButton('Reload scene', () => openScene(state.scene.path), 'button button-primary'));
  } else if (prompt.kind === 'add_column') {
    row.appendChild(makeButton('Add ' + prompt.suggested + ' column', () => {
      state.pendingOp = { op: prompt.op };
      composer.prompt = null;
      previewScene({ kind: 'add_column', platform: prompt.platform });
    }, 'button button-primary'));
    row.appendChild(makeButton('Cancel', () => {
      composer.prompt = null;
      composer.message = '';
      composer.messageTone = '';
      renderComposer();
    }, 'button button-secondary'));
  } else if (prompt.kind === 'ambiguous') {
    for (const candidate of prompt.candidates || []) {
      row.appendChild(makeButton(candidate, () => {
        composer.column = candidate;
        composer.columnTouched = true;
        composer.prompt = null;
        previewScene(Object.assign({}, prompt.op, { column: candidate }));
      }, 'button button-secondary'));
    }
  }
  element.appendChild(row);
  if (prompt.kind === 'replace' && prompt.diff) {
    const pre = document.createElement('pre');
    pre.textContent = prompt.diff;
    element.appendChild(pre);
  }
}

function renderComposer() {
  const root = byId('composer');
  if (!root) return;
  const composer = composerState();
  if (!state.scene) {
    root.hidden = true;
    return;
  }
  root.hidden = false;
  const selection = byId('composer-selection');
  if (selection) {
    selection.textContent = composer.selectionLabel ||
      'Select an element in the tree or on the screenshot.';
  }
  setInputValue(byId('composer-locator'), composer.locator);
  setInputValue(byId('composer-row'), composer.row);
  byId('composer-row-new').classList.toggle('is-active', composer.rowMode === 'new');
  byId('composer-row-existing').classList.toggle('is-active', composer.rowMode === 'existing');
  byId('composer-row-new').setAttribute('aria-pressed', composer.rowMode === 'new' ? 'true' : 'false');
  byId('composer-row-existing').setAttribute('aria-pressed', composer.rowMode === 'existing' ? 'true' : 'false');
  byId('composer-row-field').hidden = composer.rowMode !== 'new';
  byId('composer-existing').hidden = composer.rowMode !== 'existing';
  setInputValue(byId('composer-row-filter'), composer.existingFilter);
  renderComposerSuggestions();
  renderComposerLocatorState();
  renderComposerRows();
  renderComposerColumns();
  renderComposerRowState();
  renderComposerDiff();
  renderComposerActions();
  renderComposerMessage();
}

function focusComposer() {
  activatePanel('scenes');
  if (!state.scene) {
    toast('Open or create a scene first.', true);
    byId('scene-search').focus();
    return;
  }
  const composer = composerState();
  composer.rowMode = 'new';
  composer.row = state.selectedNode ? nodeSeedName(state.selectedNode) : '';
  composer.rowTouched = false;
  if (!composer.locatorTouched) composer.locator = bestSuggestionLocator();
  composer.prompt = null;
  invalidateComposerPreview();
  renderComposer();
  byId('composer').scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  byId('composer-locator').focus();
}

async function refreshScenes() {
  const data = await api('/api/scenes');
  state.sceneList = data.scenes || [];
  const list = byId('scene-list');
  if (!list) return;
  clear(list);
  for (const scene of state.sceneList) {
    const option = document.createElement('option');
    option.value = scene.path;
    option.label = scene.name + ' · ' + scene.bytes + ' B';
    list.appendChild(option);
  }
  if (state.scene) {
    setInputValue(byId('scene-search'), state.scene.path);
  } else if (!state.sceneList.length) {
    byId('scene-meta').textContent = 'No scenes found. Create one with New scene…';
  }
}

function openSceneFromInput() {
  const input = byId('scene-search');
  const value = input.value.trim();
  if (!value) {
    toast('Choose a scene first.', true);
    return;
  }
  const match = state.sceneList.find((scene) => scene.path === value) ||
    state.sceneList.find((scene) => scene.name === value);
  openScene(match ? match.path : value);
}

async function openScene(path) {
  const wanted = path || byId('scene-search').value.trim();
  if (!wanted) {
    toast('Choose a scene first.', true);
    return false;
  }
  const previousPath = state.scene ? state.scene.path : '';
  cancelComposerWork();
  try {
    const scene = await api('/api/scenes/open?path=' + encodeURIComponent(wanted));
    state.scene = scene;
    state.edit = null;
    state.pendingOp = null;
    state.sceneStale = null;
    state.verification = null;
    state.renamingRow = null;
    const composer = composerState();
    composer.prompt = null;
    composer.message = '';
    composer.messageTone = '';
    composer.locatorInfo = null;
    if (previousPath !== scene.path) {
      composer.rowMode = 'new';
      composer.row = state.selectedNode ? nodeSeedName(state.selectedNode) : '';
      composer.rowTouched = false;
      composer.column = '';
      composer.columnTouched = false;
      composer.locator = bestSuggestionLocator();
      composer.locatorTouched = false;
      composer.existingFilter = '';
    }
    if (!composer.platformTouched && platformOfSelection()) {
      composer.platform = platformOfSelection();
    }
    if (!composer.columnTouched || !findSceneColumn(composer.column)) {
      composer.column = autoColumnName();
      composer.columnTouched = false;
    }
    if (composer.rowMode === 'existing' && composer.row && !findScenePiece(composer.row)) {
      composer.row = '';
      composer.rowTouched = false;
    }
    setInputValue(byId('scene-search'), scene.path);
    renderScene();
    if (composer.locator) scheduleComposerResolve();
    return true;
  } catch (error) {
    toast(error.message, true);
    return false;
  }
}

function toggleSceneCreate(show) {
  const form = byId('scene-create');
  const want = typeof show === 'boolean' ? show : form.hidden;
  form.hidden = !want;
  if (!want) return;
  const platforms = byId('scene-new-platforms');
  if (!platforms.value) platforms.value = composerPlatform() || 'android';
  byId('scene-new-path').focus();
}

async function createSceneFromForm() {
  const pathInput = byId('scene-new-path');
  const nameInput = byId('scene-new-name');
  const platformsInput = byId('scene-new-platforms');
  let path = pathInput.value.trim();
  let name = nameInput.value.trim();
  if (!path) {
    toast('Enter a scene path.', true);
    pathInput.focus();
    return;
  }
  if (!path.toLowerCase().endsWith('.scene')) path += '.scene';
  if (!name) name = path.split('/').pop().replace(/\.scene$/i, '');
  const platforms = platformsInput.value.split(',')
    .map((value) => value.trim())
    .filter(Boolean);
  try {
    const result = await api('/api/scenes/create', { body: { path, name, platforms } });
    toast('Created ' + (result.path || path) + '.');
    await refreshScenes();
    await openScene(result.path || path);
    toggleSceneCreate(false);
    pathInput.value = '';
    nameInput.value = '';
  } catch (error) {
    toast(error.message, true);
  }
}

function renderSceneMeta() {
  const meta = byId('scene-meta');
  const status = byId('scene-status');
  if (!meta || !status) return;
  const scene = state.scene;
  if (!scene) {
    meta.textContent = state.sceneList.length
      ? 'No scene open.'
      : 'No scenes found. Create one with New scene…';
    status.hidden = true;
    return;
  }
  const doc = sceneDocument();
  const columns = (doc.columns || [])
    .map((column) => column.name + (column.platform ? ' (' + column.platform + ')' : ''))
    .join(', ');
  const lines = [
    scene.path,
    'revision ' + String(scene.revision || '').slice(0, 12),
    'columns: ' + (columns || '(none)'),
  ];
  if (state.edit) lines.push('preview pending — not committed');
  if (state.sceneStale) {
    const previous = String(state.sceneStale.expected || '').slice(0, 12);
    const current = state.sceneStale.actual
      ? String(state.sceneStale.actual).slice(0, 12)
      : 'missing';
    lines.push('changed on disk: ' + previous + ' → ' + current + '; reload before committing');
  }
  if (doc.has_errors) lines.push('diagnostics: ' + (doc.diagnostics || []).join('; '));
  else lines.push('valid');
  const verification = verificationSummary(state.verification);
  if (verification) lines.push(verification);
  meta.textContent = lines.join('\n');
  status.hidden = false;
  status.className = 'status-pill';
  if (state.sceneStale) {
    status.textContent = 'stale';
    status.classList.add('error');
  } else if (doc.has_errors) {
    status.textContent = 'errors';
    status.classList.add('error');
  } else if (state.edit) {
    status.textContent = 'preview';
    status.classList.add('warn');
  } else {
    status.textContent = 'valid';
    status.classList.add('on');
  }
}

function renderSceneTable() {
  const container = byId('scene-table');
  if (!container) return;
  const scrollTop = container.scrollTop;
  const scrollLeft = container.scrollLeft;
  clear(container);
  const doc = sceneDocument();
  if (!doc) {
    container.textContent = 'Open a scene to see its rows.';
    return;
  }
  const columns = (doc.columns || []).filter((column) => Boolean(column.platform));
  const pieces = (doc.scene && doc.scene.pieces) || [];
  const count = byId('scene-table-count');
  if (count) {
    count.textContent = pieces.length + (pieces.length === 1 ? ' piece' : ' pieces');
  }
  if (!columns.length) {
    container.textContent = 'This scene has no platform columns. Add one in the composer.';
    return;
  }
  const table = document.createElement('table');
  const thead = document.createElement('thead');
  const headRow = document.createElement('tr');
  for (const label of ['Piece', 'Index']) {
    const th = document.createElement('th');
    th.textContent = label;
    headRow.appendChild(th);
  }
  for (const column of columns) {
    const th = document.createElement('th');
    th.textContent = column.name;
    th.title = column.platform || '';
    headRow.appendChild(th);
  }
  const actionsHead = document.createElement('th');
  const actionsLabel = document.createElement('span');
  actionsLabel.className = 'sr-only';
  actionsLabel.textContent = 'Row actions';
  actionsHead.appendChild(actionsLabel);
  headRow.appendChild(actionsHead);
  thead.appendChild(headRow);
  table.appendChild(thead);

  const tbody = document.createElement('tbody');
  if (!pieces.length) {
    const tr = document.createElement('tr');
    const td = document.createElement('td');
    td.colSpan = columns.length + 3;
    td.className = 'empty-cell';
    td.textContent = 'No pieces yet. Select an element and preview a new row.';
    tr.appendChild(td);
    tbody.appendChild(tr);
  }
  const composer = composerState();
  for (const piece of pieces) {
    const tr = document.createElement('tr');
    const nameCell = document.createElement('td');
    if (state.renamingRow === piece.name) {
      const input = document.createElement('input');
      input.className = 'row-rename';
      input.value = piece.name;
      input.setAttribute('aria-label', 'New piece name');
      input.addEventListener('keydown', (event) => {
        if (event.key === 'Enter') {
          event.preventDefault();
          commitRename(piece.name, input.value);
        } else if (event.key === 'Escape') {
          state.renamingRow = null;
          renderSceneTable();
        }
      });
      nameCell.appendChild(input);
      nameCell.appendChild(makeButton('Save', () => commitRename(piece.name, input.value), 'button button-primary small row-action'));
      nameCell.appendChild(makeButton('Cancel', () => {
        state.renamingRow = null;
        renderSceneTable();
      }, 'button button-secondary small row-action'));
    } else {
      const code = document.createElement('code');
      code.textContent = piece.name;
      nameCell.appendChild(code);
    }
    tr.appendChild(nameCell);
    const indexCell = document.createElement('td');
    indexCell.textContent = String(piece.index || 0);
    tr.appendChild(indexCell);
    for (const column of columns) {
      const td = document.createElement('td');
      const raw = selectorFor(piece, column.platform);
      td.className = 'cell' + (raw ? '' : ' empty-cell');
      if (composer.row === piece.name && composer.column === column.name) {
        td.classList.add('picked');
      }
      if (state.edit && state.edit.column === column.name) td.classList.add('pending');
      td.textContent = raw || '—';
      td.title = raw || 'Empty cell — select an element, then click to fill';
      td.addEventListener('click', () => selectComposerCell(piece.name, column.name, raw));
      tr.appendChild(td);
    }
    const actions = document.createElement('td');
    actions.className = 'row-actions';
    actions.appendChild(makeButton('Rename', () => {
      state.renamingRow = piece.name;
      renderSceneTable();
    }, 'button button-secondary small row-action'));
    actions.appendChild(makeButton('Remove', () => removeSceneRow(piece.name), 'button button-secondary small row-action danger-text'));
    tr.appendChild(actions);
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  container.appendChild(table);
  container.scrollTop = scrollTop;
  container.scrollLeft = scrollLeft;
}

function commitRename(oldName, newName) {
  const name = String(newName || '').trim();
  if (!name) {
    toast('Enter a piece name.', true);
    return;
  }
  state.renamingRow = null;
  if (name === oldName) {
    renderSceneTable();
    return;
  }
  const composer = composerState();
  composer.rowMode = 'existing';
  composer.row = oldName;
  composer.rowTouched = true;
  previewScene({ kind: 'rename_row', row: oldName, new_name: name });
}

function removeSceneRow(name) {
  const composer = composerState();
  composer.rowMode = 'existing';
  composer.row = name;
  composer.rowTouched = true;
  previewScene({ kind: 'remove_row', row: name });
}

function renderSceneActions() {
  const actions = byId('scene-actions');
  if (!actions) return;
  clear(actions);
  if (!state.scene) return;
  actions.appendChild(makeButton('Validate scene', validateScene, 'button button-secondary small'));
  actions.appendChild(makeButton('Undo last inspector edit', undoScene, 'button button-secondary small'));
}

function renderScene() {
  renderSceneMeta();
  renderSceneTable();
  renderSceneActions();
  renderComposer();
}

function previewComposer() {
  const composer = composerState();
  if (!state.scene) {
    toast('Open a scene first.', true);
    return;
  }
  composer.prompt = null;
  const locator = composer.locator.trim();
  if (!locator) {
    setComposerMessage('Enter or pick a locator.', 'warn');
    return;
  }
  const column = findSceneColumn(composer.column);
  if (!column) {
    setComposerMessage('Choose a column for this element.', 'warn');
    return;
  }
  const row = composer.row.trim();
  if (!row) {
    setComposerMessage(
      composer.rowMode === 'new' ? 'Name the new piece.' : 'Choose an existing piece.',
      'warn'
    );
    return;
  }
  let op;
  if (composer.rowMode === 'new') {
    op = { kind: 'add_element', row, column: column.name, locator };
  } else {
    const piece = findScenePiece(row);
    if (!piece) {
      setComposerMessage('The selected piece no longer exists; choose it again.', 'warn');
      return;
    }
    const existing = selectorFor(piece, column.platform);
    op = existing
      ? { kind: 'replace_cell', row, column: column.name, locator, confirm: false }
      : { kind: 'fill_cell', row, column: column.name, locator };
  }
  composer.message = '';
  composer.messageTone = '';
  previewScene(op);
}

async function previewScene(op) {
  if (!state.scene) {
    toast('Open a scene first.', true);
    return;
  }
  const composer = composerState();
  const seq = composer.requestSeq + 1;
  composer.requestSeq = seq;
  composer.busy = true;
  composer.prompt = null;
  composer.message = '';
  composer.messageTone = '';
  renderComposerActions();
  try {
    const edit = await api('/api/scenes/preview', {
      body: { path: state.scene.path, base_revision: state.scene.revision, op },
    });
    if (seq !== composer.requestSeq) return;
    state.edit = edit;
    state.sceneStale = null;
    state.verification = null;
    composer.lastOp = op;
    composer.busy = false;
    renderScene();
  } catch (error) {
    if (seq !== composer.requestSeq) return;
    composer.busy = false;
    if (error.code === 'SCENE_CONFIRM_REQUIRED') {
      composer.prompt = { kind: 'replace', op, diff: (error.details && error.details.diff) || '' };
      composer.message = 'This cell already contains a locator. Confirm the replacement preview.';
      composer.messageTone = 'warn';
    } else if (error.code === 'AMBIGUOUS_COLUMN') {
      composer.prompt = {
        kind: 'ambiguous',
        op,
        candidates: (error.details && error.details.candidates) || [],
      };
      composer.message = error.message;
      composer.messageTone = 'warn';
    } else if (error.code === 'MISSING_COLUMN' && op.kind !== 'add_column') {
      const details = error.details || {};
      composer.prompt = {
        kind: 'add_column',
        op,
        platform: details.platform,
        suggested: details.suggested || details.platform,
      };
      composer.message = error.message;
      composer.messageTone = 'warn';
    } else if (error.code === 'SCENE_CONFLICT') {
      state.sceneStale = state.sceneStale ||
        { expected: state.scene.revision, actual: null };
      composer.prompt = { kind: 'reload' };
      composer.message = 'The scene changed on disk. Reload it before previewing again.';
      composer.messageTone = 'error';
    } else {
      composer.message = error.message;
      composer.messageTone = 'error';
    }
    renderScene();
  }
}

function discardComposerPreview() {
  cancelComposerWork();
  state.edit = null;
  state.pendingOp = null;
  state.verification = null;
  const composer = composerState();
  composer.lastOp = null;
  composer.prompt = null;
  composer.message = '';
  composer.messageTone = '';
  renderScene();
}

async function commitEdit(edit) {
  const composer = composerState();
  const op = composer.lastOp;
  const seq = composer.requestSeq + 1;
  composer.requestSeq = seq;
  composer.busy = true;
  renderComposerActions();
  try {
    const result = await api('/api/scenes/commit', { body: { edit_id: edit.edit_id } });
    const pending = state.pendingOp;
    state.pendingOp = null;
    state.edit = null;
    composer.lastOp = null;
    composer.prompt = null;
    await refreshScenes();
    await openScene(result.path);
    state.verification = result.verification || null;
    if (pending && pending.op) {
      await previewScene(pending.op);
    }
    if (op) {
      if (op.kind === 'add_element' || op.kind === 'fill_cell' || op.kind === 'replace_cell') {
        composer.rowMode = 'existing';
        composer.row = op.row;
        composer.rowTouched = true;
        composer.column = op.column || composer.column;
        composer.columnTouched = Boolean(op.column);
        composer.locator = op.locator;
        composer.locatorTouched = true;
      } else if (op.kind === 'rename_row') {
        composer.rowMode = 'existing';
        composer.row = op.new_name;
        composer.rowTouched = true;
      } else if (op.kind === 'remove_row') {
        if (composer.row === op.row) {
          composer.row = '';
          composer.rowTouched = false;
        }
      }
    }
    const verification = result.verification || {};
    let message = 'Committed ' + result.path + ' (' + String(result.revision || '').slice(0, 12) + ').';
    let tone = '';
    if (verification.status === 'verified') {
      message += ' Locator verified.';
      tone = 'ok';
    } else if (verification.status === 'warning' || verification.status === 'invalid') {
      message += ' ' + verificationSummary(verification) + '.';
      tone = 'warn';
    } else if (verification.status === 'unavailable') {
      message += ' Attach a device to verify the written locator.';
    }
    composer.message = message;
    composer.messageTone = tone;
    composer.busy = false;
    renderScene();
    if (composer.locator) scheduleComposerResolve();
    toast(message, tone === 'warn');
  } catch (error) {
    composer.busy = false;
    composer.message = error.message;
    composer.messageTone = 'error';
    renderScene();
  }
}

async function validateScene() {
  if (!state.scene) {
    toast('Open a scene first.', true);
    return;
  }
  try {
    const data = await api('/api/scenes/preview', {
      body: { path: state.scene.path, op: { kind: 'validate' } },
    });
    const doc = data.document || {};
    const composer = composerState();
    composer.message = doc.has_errors
      ? 'Validation errors: ' + (doc.diagnostics || []).join('; ')
      : 'Scene is valid.';
    composer.messageTone = doc.has_errors ? 'error' : 'ok';
    renderComposerMessage();
    toast(doc.has_errors
      ? 'Validation found errors:\n' + (doc.diagnostics || []).join('\n')
      : 'Scene is valid.', doc.has_errors);
  } catch (error) {
    toast(error.message, true);
  }
}

async function undoScene() {
  if (!state.scene) {
    toast('Open a scene first.', true);
    return;
  }
  try {
    const result = await api('/api/scenes/undo', { body: { path: state.scene.path } });
    await refreshScenes();
    await openScene(result.path);
    const composer = composerState();
    composer.message = 'Undid the last inspector edit; restored revision ' +
      String(result.revision || '').slice(0, 12) + '.';
    composer.messageTone = 'ok';
    renderComposerMessage();
    toast('Undid the last inspector edit for ' + result.path + '.');
  } catch (error) {
    toast(error.message, true);
  }
}

// ---------------------------------------------------------------------------
// Screenshot polling
// ---------------------------------------------------------------------------

async function loadScreenshot() {
  if (state.screenshotBusy) return;
  if (state.frozen || !state.status || !state.status.attached) return;
  state.screenshotBusy = true;
  try {
    const query = '?t=' + Date.now() + (TOKEN ? '&token=' + encodeURIComponent(TOKEN) : '');
    const response = await fetch('/api/screenshot' + query, { headers: authHeaders() });
    if (!response.ok) {
      let message = 'screenshot request failed with HTTP ' + response.status;
      try {
        const payload = await response.json();
        if (payload && payload.error && payload.error.message) message = payload.error.message;
      } catch (error) {
        // Keep the HTTP status message.
      }
      throw new Error(message);
    }
    const blob = await response.blob();
    const objectUrl = URL.createObjectURL(blob);
    const image = byId('screenshot');
    await new Promise((resolve, reject) => {
      image.onload = () => resolve();
      image.onerror = () => reject(new Error('the screenshot could not be decoded'));
      image.src = objectUrl;
    });
    URL.revokeObjectURL(objectUrl);
    state.hasFrame = true;
    state.screenshotFailures = 0;
    state.frameNote = '';
    state.frameTone = frameToneOf(image);
    byId('stage-empty').hidden = true;
    drawOverlay();
    renderStatus();
  } catch (error) {
    state.screenshotFailures = Math.min(6, state.screenshotFailures + 1);
    state.frameNote = state.screenshotFailures > 1 ? 'screenshot unavailable' : '';
    state.frameTone = '';
    renderStatus();
  } finally {
    state.screenshotBusy = false;
    scheduleScreenshot();
  }
}

function scheduleScreenshot() {
  clearTimeout(state.screenshotTimer);
  if (state.frozen || !state.status || !state.status.attached) return;
  const backoff = Math.min(4000, Math.max(100, state.pollMs) * Math.pow(2, state.screenshotFailures));
  state.screenshotTimer = setTimeout(loadScreenshot, state.screenshotFailures ? backoff : Math.max(100, state.pollMs));
}

// ---------------------------------------------------------------------------
// Live events and boot
// ---------------------------------------------------------------------------

function connectEvents() {
  const query = TOKEN ? '?token=' + encodeURIComponent(TOKEN) : '';
  const source = new EventSource('/api/events' + query);
  state.events = source;
  source.onopen = () => {
    state.eventsOk = true;
    renderStatus();
  };
  source.onerror = () => {
    state.eventsOk = false;
    renderStatus();
  };
  source.addEventListener('hello', (event) => {
    try {
      const data = JSON.parse(event.data);
      if (data.status) applyStatus(data.status);
    } catch (error) {
      // Ignore malformed keep-alive data.
    }
  });
  source.addEventListener('snapshot', (event) => {
    try {
      const data = JSON.parse(event.data);
      // The initial SSE snapshot carries the full status document, whose
      // attachment status is nested under `status`.
      if (data.status) applyStatus(data.status.status || data.status);
      if (state.frozen) return;
      if (data.snapshot) setSnapshot(data.snapshot);
    } catch (error) {
      toast('The inspector sent an unreadable snapshot.', true);
    }
  });
  source.addEventListener('update', (event) => {
    try {
      const data = JSON.parse(event.data);
      if (data.kind === 'scene') {
        applySceneEvent(data);
        return;
      }
      if (data.status) applyStatus(data.status);
      if (data.kind === 'status') return;
      if (state.frozen) return;
      if (data.kind === 'full' && data.snapshot) {
        setSnapshot(data.snapshot);
        return;
      }
      if (data.kind === 'delta' && data.delta) {
        if (!applyDelta(data.delta)) {
          refreshSnapshot();
          return;
        }
        if (data.screen) state.snapshot.screen = data.screen;
        if (data.degraded) state.snapshot.degraded = data.degraded;
        if (typeof data.settled === 'boolean') state.snapshot.settled = data.settled;
        state.nodeIndex = new Map(state.snapshot.nodes.map((node) => [node.id, node]));
        onSnapshot();
      }
    } catch (error) {
      refreshSnapshot();
    }
  });
  window.addEventListener('beforeunload', () => source.close());
}

function applyDelta(delta) {
  const snapshot = state.snapshot;
  if (!snapshot || !delta || delta.base_rev !== snapshot.rev) return false;
  let nodes = Array.isArray(snapshot.nodes) ? snapshot.nodes.slice() : [];
  const ops = Array.isArray(delta.ops) ? delta.ops : [];
  for (const op of ops) {
    if (!op || !op.op) continue;
    if (op.op === 'remove') {
      nodes = nodes.filter((node) => node.id !== op.id);
    } else if (op.op === 'update' && op.node) {
      const index = nodes.findIndex((node) => node.id === op.node.id);
      if (index >= 0) nodes[index] = op.node;
    } else if (op.op === 'add' && op.node) {
      nodes.push(op.node);
    } else if (op.op === 'move') {
      const node = nodes.find((candidate) => candidate.id === op.id);
      if (node) node.parent_id = op.parent_id;
    } else if (op.op === 'reorder') {
      const index = new Map(nodes.map((node) => [node.id, node]));
      nodes = (op.ids || []).map((id) => index.get(id)).filter(Boolean);
    }
  }
  snapshot.nodes = nodes;
  snapshot.rev = delta.rev;
  return true;
}

// ---------------------------------------------------------------------------
// Workspace chrome: tabs, theme, command palette and overlays
// ---------------------------------------------------------------------------

function storePreference(key, value) {
  try { localStorage.setItem(key, value); } catch (error) { /* private mode */ }
}

function loadPreference(key, fallback) {
  try { return localStorage.getItem(key) || fallback; } catch (error) { return fallback; }
}

function applyTheme(theme) {
  const resolved = theme === 'light' ? 'light' : 'dark';
  document.documentElement.dataset.theme = resolved;
  const button = byId('theme-toggle');
  if (button) {
    button.title = resolved === 'light' ? 'Switch to dark theme' : 'Switch to light theme';
    button.setAttribute('aria-pressed', resolved === 'light' ? 'true' : 'false');
  }
}

function initTheme() {
  const stored = loadPreference(THEME_KEY, '');
  if (stored === 'light' || stored === 'dark') {
    applyTheme(stored);
    return;
  }
  const prefersLight = window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches;
  applyTheme(prefersLight ? 'light' : 'dark');
}

function toggleTheme() {
  const next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  applyTheme(next);
  storePreference(THEME_KEY, next);
}

function activatePanel(name, options) {
  const valid = ['elements', 'locators', 'scenes', 'session'];
  const target = valid.includes(name) ? name : 'elements';
  state.ui.panel = target;
  for (const tab of document.querySelectorAll('[data-panel-tab]')) {
    const active = tab.dataset.panelTab === target;
    tab.classList.toggle('is-active', active);
    tab.setAttribute('aria-selected', active ? 'true' : 'false');
    tab.tabIndex = active ? 0 : -1;
  }
  for (const pane of document.querySelectorAll('[data-panel]')) {
    pane.classList.toggle('is-active', pane.dataset.panel === target);
  }
  if (!(options && options.silent)) storePreference(PANEL_KEY, target);
  if (target === 'session') renderStatus();
}

const FOCUSABLE = 'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

// Keeps Tab and Shift+Tab inside a modal overlay so keyboard users cannot
// tab into the page behind it.
function trapFocus(container, event) {
  if (event.key !== 'Tab') return false;
  const items = Array.from(container.querySelectorAll(FOCUSABLE))
    .filter((element) => !element.hidden && element.getClientRects().length > 0);
  if (!items.length) return false;
  const first = items[0];
  const last = items[items.length - 1];
  if (event.shiftKey && (document.activeElement === first || !container.contains(document.activeElement))) {
    event.preventDefault();
    last.focus();
    return true;
  }
  if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
    return true;
  }
  return false;
}

function handleTabKey(event, name) {
  const order = ['elements', 'locators', 'scenes', 'session'];
  const index = order.indexOf(name);
  if (index < 0) return;
  let next = null;
  if (event.key === 'ArrowRight') next = (index + 1) % order.length;
  else if (event.key === 'ArrowLeft') next = (index + order.length - 1) % order.length;
  else if (event.key === 'Home') next = 0;
  else if (event.key === 'End') next = order.length - 1;
  if (next === null) return;
  event.preventDefault();
  activatePanel(order[next]);
  const tab = document.querySelector('[data-panel-tab="' + order[next] + '"]');
  if (tab) tab.focus();
}

function openShortcuts() {
  state.ui.shortcutsOpen = true;
  state.ui.shortcutsReturnFocus = document.activeElement;
  byId('shortcuts').hidden = false;
  byId('shortcuts-close').focus();
}

function closeShortcuts() {
  state.ui.shortcutsOpen = false;
  byId('shortcuts').hidden = true;
  const previous = state.ui.shortcutsReturnFocus;
  state.ui.shortcutsReturnFocus = null;
  if (previous && typeof previous.focus === 'function' && previous.isConnected) previous.focus();
}

function paletteCommands() {
  const attached = Boolean(state.status && state.status.attached);
  const selection = state.selectedId && !state.selectionStale;
  const readonly = Boolean(state.status && state.status.lease && state.status.lease.mode === 'readonly');
  const interactive = attached && !state.frozen && !readonly;
  const commands = [
    { label: 'Refresh snapshot and screenshot', group: 'Session', glyph: 'RF', run: refreshAll },
    { label: state.frozen ? 'Unfreeze live updates' : 'Freeze live updates', group: 'Session', glyph: 'FZ', when: attached, run: () => { byId('freeze').checked = !state.frozen; toggleFreeze(); } },
    { label: 'Attach selected device', group: 'Session', glyph: 'AT', when: !attached, run: attachDevice },
    { label: 'Detach device', group: 'Session', glyph: 'DT', when: attached, run: detachDevice },
    { label: 'Open session details', group: 'Session', glyph: 'SD', run: () => activatePanel('session') },
    { label: 'Search elements', group: 'Navigate', glyph: 'SE', run: () => { activatePanel('elements'); byId('tree-filter').focus(); } },
    { label: 'Open locator lab', group: 'Navigate', glyph: 'LL', run: () => { activatePanel('locators'); byId('locator-input').focus(); } },
    { label: 'Open scene authoring', group: 'Navigate', glyph: 'SC', run: () => activatePanel('scenes') },
    { label: 'New scene…', group: 'Scenes', glyph: 'NS', run: () => { activatePanel('scenes'); if (byId('scene-create').hidden) toggleSceneCreate(true); } },
    { label: 'Open scene…', group: 'Scenes', glyph: 'OS', run: () => { activatePanel('scenes'); byId('scene-search').focus(); } },
    { label: 'Expand all elements', group: 'Elements', glyph: 'EX', run: expandAll },
    { label: 'Collapse all elements', group: 'Elements', glyph: 'CO', run: collapseAll },
    { label: 'Copy selected node JSON', group: 'Clipboard', glyph: 'CJ', when: Boolean(state.selectedNode), run: () => copyText(JSON.stringify(state.selectedNode, null, 2), 'Node JSON') },
    { label: 'Copy best locator for selection', group: 'Clipboard', glyph: 'CL', when: state.suggestions.length > 0, run: () => copyText(state.suggestions[0].locator, 'Locator') },
    { label: 'Copy snapshot JSON', group: 'Clipboard', glyph: 'CS', when: attached, run: () => copyText(JSON.stringify(state.snapshot || {}, null, 2), 'Snapshot JSON') },
    { label: 'Copy session status', group: 'Clipboard', glyph: 'CT', run: () => copyText(JSON.stringify(state.meta || state.status || {}, null, 2), 'Status JSON') },
    { label: state.visualMode ? 'Turn region selection off' : 'Turn region selection on', group: 'Input', glyph: 'RG', when: attached, run: () => setVisualMode(!state.visualMode) },
    { label: 'Tap selected element', group: 'Input', glyph: 'TP', when: interactive && selection, run: tapSelected },
    { label: 'Send Back key', group: 'Input', glyph: 'BK', when: interactive, run: () => sendKey('back') },
    { label: 'Send Home key', group: 'Input', glyph: 'HM', when: interactive, run: () => sendKey('home') },
    { label: 'Send OK key', group: 'Input', glyph: 'OK', when: interactive, run: () => sendKey('ok') },
    { label: 'Scroll down', group: 'Input', glyph: 'DN', when: interactive, run: () => sendScroll('down', 1) },
    { label: 'Scroll up', group: 'Input', glyph: 'UP', when: interactive, run: () => sendScroll('up', 1) },
    { label: 'Toggle colour theme', group: 'Workspace', glyph: 'TH', run: toggleTheme },
    { label: 'Keyboard shortcuts', group: 'Workspace', glyph: 'KB', run: openShortcuts },
  ];
  return commands.filter((command) => command.when !== false);
}

function closePalette() {
  state.ui.paletteOpen = false;
  byId('palette').hidden = true;
  const previous = state.ui.paletteReturnFocus;
  state.ui.paletteReturnFocus = null;
  if (previous && typeof previous.focus === 'function' && previous.isConnected) previous.focus();
}

function renderPalette() {
  const input = byId('palette-input');
  const list = byId('palette-list');
  const query = input.value.trim().toLowerCase();
  const all = paletteCommands();
  const items = query
    ? all.filter((command) => (command.label + ' ' + command.group).toLowerCase().includes(query))
    : all;
  state.ui.paletteItems = items;
  if (state.ui.paletteIndex >= items.length) state.ui.paletteIndex = Math.max(0, items.length - 1);
  clear(list);
  if (!items.length) {
    const empty = document.createElement('div');
    empty.className = 'palette-empty';
    empty.textContent = 'No commands match “' + input.value.trim() + '”.';
    list.appendChild(empty);
    return;
  }
  items.forEach((command, index) => {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'palette-item' + (index === state.ui.paletteIndex ? ' is-active' : '');
    button.setAttribute('role', 'option');
    button.setAttribute('aria-selected', index === state.ui.paletteIndex ? 'true' : 'false');
    const glyph = document.createElement('span');
    glyph.className = 'glyph';
    glyph.textContent = command.glyph || '•';
    button.appendChild(glyph);
    const label = document.createElement('span');
    label.className = 'label';
    label.textContent = command.label;
    button.appendChild(label);
    const group = document.createElement('span');
    group.className = 'group';
    group.textContent = command.group;
    button.appendChild(group);
    button.addEventListener('click', () => runPaletteCommand(index));
    list.appendChild(button);
  });
}

function runPaletteCommand(index) {
  const command = state.ui.paletteItems[index];
  if (!command) return;
  closePalette();
  try {
    command.run();
  } catch (error) {
    toast(error.message, true);
  }
}

function openPalette() {
  state.ui.paletteOpen = true;
  state.ui.paletteIndex = 0;
  state.ui.paletteReturnFocus = document.activeElement;
  const input = byId('palette-input');
  input.value = '';
  byId('palette').hidden = false;
  renderPalette();
  input.focus();
}

function handlePaletteKey(event) {
  if (!state.ui.paletteOpen) return;
  if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    closePalette();
  } else if (event.key === 'ArrowDown') {
    event.preventDefault();
    event.stopPropagation();
    if (state.ui.paletteItems.length) {
      state.ui.paletteIndex = (state.ui.paletteIndex + 1) % state.ui.paletteItems.length;
      renderPalette();
    }
  } else if (event.key === 'ArrowUp') {
    event.preventDefault();
    event.stopPropagation();
    if (state.ui.paletteItems.length) {
      state.ui.paletteIndex = (state.ui.paletteIndex - 1 + state.ui.paletteItems.length) % state.ui.paletteItems.length;
      renderPalette();
    }
  } else if (event.key === 'Enter') {
    event.preventDefault();
    event.stopPropagation();
    runPaletteCommand(state.ui.paletteIndex);
  }
}

async function refreshAll() {
  await refreshStatus();
  await refreshSnapshot();
  loadScreenshot();
}

function initUi() {
  initTheme();
  const storedPanel = loadPreference(PANEL_KEY, 'elements');
  activatePanel(storedPanel, { silent: true });
  const storedDetails = loadPreference(DETAILS_TAB_KEY, 'overview');
  if (['overview', 'attributes', 'raw'].includes(storedDetails)) state.ui.detailsTab = storedDetails;

  for (const tab of document.querySelectorAll('[data-panel-tab]')) {
    tab.addEventListener('click', () => activatePanel(tab.dataset.panelTab));
    tab.addEventListener('keydown', (event) => handleTabKey(event, tab.dataset.panelTab));
  }
  byId('theme-toggle').addEventListener('click', toggleTheme);
  byId('palette-open').addEventListener('click', openPalette);
  byId('palette-input').addEventListener('input', () => {
    state.ui.paletteIndex = 0;
    renderPalette();
  });
  byId('palette-input').addEventListener('keydown', handlePaletteKey);
  byId('palette').addEventListener('mousedown', (event) => {
    if (event.target === byId('palette')) closePalette();
  });
  byId('shortcuts-open').addEventListener('click', openShortcuts);
  byId('shortcuts-close').addEventListener('click', closeShortcuts);
  byId('shortcuts').addEventListener('mousedown', (event) => {
    if (event.target === byId('shortcuts')) closeShortcuts();
  });
  byId('sidebar-toggle').addEventListener('click', () => {
    document.body.classList.toggle('sidebar-collapsed');
    window.dispatchEvent(new Event('resize'));
  });
  byId('tree-filter-clear').addEventListener('click', clearTreeFilter);
  byId('stage-center').addEventListener('click', () => {
    const viewport = byId('stage-viewport');
    const stage = byId('stage');
    if (viewport && stage) stage.scrollIntoView({ behavior: 'smooth', block: 'center', inline: 'center' });
  });
  byId('footer-session').addEventListener('click', () => activatePanel('session'));
  byId('session-copy-snapshot').addEventListener('click', () => {
    copyText(JSON.stringify(state.snapshot || {}, null, 2), 'Snapshot JSON');
  });
  byId('session-copy-status').addEventListener('click', () => {
    copyText(JSON.stringify(state.meta || state.status || {}, null, 2), 'Status JSON');
  });
}

function bindUi() {
  initUi();
  byId('attach').addEventListener('click', attachDevice);
  byId('device-select').addEventListener('change', refreshSelectedDeviceApps);
  byId('detach').addEventListener('click', detachDevice);
  byId('app-open').addEventListener('click', () => switchApp('launch'));
  byId('app-activate').addEventListener('click', () => switchApp('activate'));
  byId('app-terminate').addEventListener('click', () => switchApp('terminate'));
  byId('app-background').addEventListener('click', () => switchApp('background'));
  byId('system-notifications').addEventListener('click', () => openSystem('notifications'));
  byId('system-settings').addEventListener('click', () => openSystem('settings'));
  byId('freeze').addEventListener('change', toggleFreeze);
  byId('refresh').addEventListener('click', refreshAll);
  byId('expand-all').addEventListener('click', expandAll);
  byId('collapse-all').addEventListener('click', collapseAll);
  byId('tree-filter').addEventListener('input', onFilterInput);
  byId('tree-filter').addEventListener('keydown', (event) => {
    // The documented Shift+Esc clear must work while the filter has focus;
    // the global handler ignores keys typed into inputs.
    if (event.key === 'Escape' && event.shiftKey) {
      event.preventDefault();
      clearTreeFilter();
    }
  });
  byId('tree').addEventListener('scroll', () => {
    window.requestAnimationFrame(renderTree);
  });

  byId('resolve').addEventListener('click', () => resolveLocator(undefined, { reveal: false }));
  byId('verify').addEventListener('click', verifyLocator);
  byId('clear-matches').addEventListener('click', clearMatches);
  byId('locator-input').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') resolveLocator(undefined, { reveal: true });
  });
  let locatorTimer = 0;
  byId('locator-input').addEventListener('input', (event) => {
    clearTimeout(locatorTimer);
    const value = event.target.value.trim();
    if (!looksLikeLocator(value)) return;
    locatorTimer = setTimeout(() => resolveLocator(value, { quiet: true }), 300);
  });

  byId('scene-open').addEventListener('click', openSceneFromInput);
  byId('scene-search').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      openSceneFromInput();
    }
  });
  byId('scene-reload').addEventListener('click', () => {
    if (state.scene) openScene(state.scene.path);
  });
  byId('scene-new-toggle').addEventListener('click', () => toggleSceneCreate());
  byId('scene-create-confirm').addEventListener('click', createSceneFromForm);
  byId('scene-create-cancel').addEventListener('click', () => toggleSceneCreate(false));
  for (const id of ['scene-new-path', 'scene-new-name', 'scene-new-platforms']) {
    byId(id).addEventListener('keydown', (event) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        createSceneFromForm();
      }
    });
  }
  byId('scene-new-path').addEventListener('input', () => {
    const path = byId('scene-new-path').value.trim();
    const name = byId('scene-new-name');
    if (!name.value && path) {
      name.value = path.split('/').pop().replace(/\.scene$/i, '');
    }
  });

  byId('composer-locator').addEventListener('input', onComposerLocatorInput);
  byId('composer-locator').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      previewComposer();
    }
  });
  byId('composer-row').addEventListener('input', (event) => {
    const composer = composerState();
    composer.row = event.target.value;
    composer.rowTouched = true;
    composer.prompt = null;
    invalidateComposerPreview();
    renderComposerRowState();
    renderComposerActions();
  });
  byId('composer-row').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      previewComposer();
    }
  });
  byId('composer-row-new').addEventListener('click', () => setComposerRowMode('new'));
  byId('composer-row-existing').addEventListener('click', () => setComposerRowMode('existing'));
  byId('composer-row-filter').addEventListener('input', (event) => {
    composerState().existingFilter = event.target.value;
    renderComposerRows();
  });
  byId('composer-preview').addEventListener('click', previewComposer);
  byId('composer-commit').addEventListener('click', () => {
    if (state.edit) commitEdit(state.edit);
  });
  byId('composer-discard').addEventListener('click', discardComposerPreview);
  byId('composer').addEventListener('keydown', (event) => {
    if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      if (state.edit) commitEdit(state.edit);
      else previewComposer();
    } else if (event.key === 'Escape') {
      const composer = composerState();
      if (composer.prompt) {
        composer.prompt = null;
        composer.message = '';
        composer.messageTone = '';
        renderComposer();
      }
    }
  });

  byId('stage').addEventListener('pointerdown', stagePointerDown);
  byId('stage').addEventListener('pointermove', stagePointerMove);
  byId('stage').addEventListener('pointerup', stagePointerUp);
  byId('region-toggle').addEventListener('click', () => setVisualMode(!state.visualMode));
  byId('stage').addEventListener('pointercancel', () => {
    state.drag = null;
    if (state.visualRect) {
      state.visualRect = null;
      drawOverlay();
    }
    byId('stage').classList.remove('dragging');
  });
  byId('stage').addEventListener('pointerleave', () => setHover(0));
  byId('stage').addEventListener('wheel', stageWheel, { passive: false });

  byId('tap-selected').addEventListener('click', tapSelected);
  byId('scroll-up').addEventListener('click', () => sendScroll('up', 1));
  byId('scroll-down').addEventListener('click', () => sendScroll('down', 1));
  byId('scroll-left').addEventListener('click', () => sendScroll('left', 1));
  byId('scroll-right').addEventListener('click', () => sendScroll('right', 1));
  byId('send-key').addEventListener('click', () => sendKey(byId('key-select').value));
  byId('send-type').addEventListener('click', sendType);
  byId('type-text').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      sendType();
    }
  });
  for (const button of document.querySelectorAll('.dpad button[data-key]')) {
    button.addEventListener('click', () => sendKey(button.dataset.key));
  }

  window.addEventListener('resize', drawOverlay);
  if (window.ResizeObserver) {
    const observer = new ResizeObserver(() => drawOverlay());
    observer.observe(byId('screenshot'));
    observer.observe(byId('stage'));
  }
  document.addEventListener('keydown', (event) => {
    if (state.ui.paletteOpen) {
      if (event.key === 'Escape') {
        event.preventDefault();
        closePalette();
        return;
      }
      trapFocus(byId('palette'), event);
      return;
    }
    if (state.ui.shortcutsOpen) {
      if (trapFocus(byId('shortcuts'), event)) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        closeShortcuts();
      }
      return;
    }
    const key = event.key;
    if ((event.ctrlKey || event.metaKey) && key.toLowerCase() === 'k') {
      event.preventDefault();
      openPalette();
      return;
    }
    if (key === '?') {
      event.preventDefault();
      openShortcuts();
      return;
    }
    const tag = (event.target && event.target.tagName || '').toLowerCase();
    const typing = tag === 'input' || tag === 'select' || tag === 'textarea' ||
      tag === 'button' || tag === 'a';
    if (typing) return;
    if (key === '/') {
      event.preventDefault();
      activatePanel('elements');
      byId('tree-filter').focus();
    } else if (key === 'f' || key === 'F') {
      byId('freeze').click();
    } else if (key === 'Escape' && event.shiftKey) {
      event.preventDefault();
      clearTreeFilter();
    } else if (key === 'Escape') {
      event.preventDefault();
      sendKey('back');
    } else if (event.ctrlKey && key === 'Enter') {
      event.preventDefault();
      sendKey('ok');
    } else if (event.ctrlKey && ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(key)) {
      event.preventDefault();
      sendKey(event.key.slice(5).toLowerCase());
    } else if (key === 'ArrowDown' || key === 'ArrowUp') {
      event.preventDefault();
      moveSelection(key === 'ArrowDown' ? 1 : -1);
    } else if ((key === 'Home' || key === 'End') && state.rows.length) {
      event.preventDefault();
      const row = key === 'Home' ? state.rows[0] : state.rows[state.rows.length - 1];
      if (row) {
        selectNode(row.node.id, { reveal: true });
        focusTreeRow(row.node.id);
      }
    } else if (key === 'Enter' && state.selectedId) {
      event.preventDefault();
      toggleCollapsed(state.selectedId);
    }
  });
}

async function init() {
  bindUi();
  populateKeys(FALLBACK_KEYS);
  connectEvents();
  try {
    await Promise.all([refreshStatus(), refreshDevices(), refreshScenes(), refreshApps()]);
  } catch (error) {
    toast(error.message, true);
  }
  await refreshSnapshot();
  if (state.status && state.status.attached) loadScreenshot();
  state.statusTimer = setInterval(pollStatus, 2000);
}

document.addEventListener('DOMContentLoaded', () => {
  init().catch((error) => toast(error.message, true));
});
