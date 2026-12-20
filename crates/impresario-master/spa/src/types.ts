// Shared data model for the inspector SPA. The server owns acquisition and
// pruning; these types mirror the normalized JSON shapes from the inspector
// API (crates/impresario-master/src/inspector/api.rs) plus the client-only
// state used for freeze, selection, composer and overlays.

export interface Bounds {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface NodeState {
  focused?: boolean;
  selected?: boolean;
  checked?: boolean;
  expanded?: boolean;
  pressed?: boolean;
  disabled?: boolean;
  readonly?: boolean;
  required?: boolean;
  hidden_by_a11y?: boolean;
  [key: string]: unknown;
}

export interface ScrollInfo {
  axis?: string;
  can_scroll_forward?: boolean;
  can_scroll_backward?: boolean;
  [key: string]: unknown;
}

export interface InspectorNode {
  id: number;
  parent_id?: number;
  role?: string;
  name?: string;
  text?: string;
  value?: string;
  label?: string;
  description?: string;
  placeholder?: string;
  test_id?: string | null;
  native_id?: string | null;
  bounds?: Bounds | null;
  visible_fraction?: number;
  state?: NodeState;
  context?: string;
  source_path?: string;
  raw?: unknown;
  children?: number;
  children_hidden_count?: number;
  escapes_clip?: boolean;
  system_ui?: boolean;
  secure?: boolean;
  scroll?: ScrollInfo | null;
  ref?: string;
  css_selector?: string;
  xpath?: string;
  widget_type?: string;
  widget_key?: string;
  source_location?: string;
}

export interface ScreenInfo {
  logical_w?: number;
  logical_h?: number;
  pixel_w?: number;
  pixel_h?: number;
  scale?: number;
  rotation?: number;
  safe_insets?: { top?: number; bottom?: number; left?: number; right?: number };
  focus_model?: string;
}

export interface DegradedInfo {
  reason?: string;
  message?: string;
  [key: string]: unknown;
}

export interface Snapshot {
  rev?: number;
  device_id?: string;
  device_name?: string;
  platform?: string;
  screen?: ScreenInfo;
  nodes?: InspectorNode[];
  degraded?: DegradedInfo[];
  stats?: Record<string, unknown>;
  settled?: boolean;
}

export interface LeaseInfo {
  mode?: string;
  owner?: string;
  [key: string]: unknown;
}

export interface InspectorStatus {
  attached?: boolean;
  device?: string | null;
  platform?: string;
  app?: string | null;
  rev?: number;
  nodes?: number;
  settled?: boolean;
  frozen?: boolean;
  readonly?: boolean;
  lease?: LeaseInfo | null;
  layer?: string;
  bridge_endpoint?: string | null;
  error?: string | null;
  session_id?: string;
  acquisition_ms?: number;
  truncated?: boolean;
  system_actions?: string[];
}

export interface InspectorMeta {
  poll_interval_ms?: number;
  frozen?: boolean;
  keys?: string[];
  workspace?: string;
  url?: string;
  version?: string;
  uptime_ms?: number;
  bind?: string;
  token_required?: boolean;
  status?: InspectorStatus | null;
  snapshot?: Snapshot | null;
}

export interface DeviceEntry {
  name: string;
  platform: string;
  type?: string;
  attached?: boolean;
}

export interface AppEntry {
  name: string;
  description?: string;
  ids?: Record<string, string>;
}

export interface LocatorSuggestion {
  locator: string;
  score?: number;
  stable?: boolean;
  notes?: string[];
}

export interface LocatorMatch {
  id: number | string;
  role?: string;
  name?: string;
  visible?: boolean;
}

export interface LocatorResolution {
  locator?: string;
  rev?: number;
  count?: number;
  unique?: boolean;
  visible?: boolean;
  stable?: boolean;
  matches?: LocatorMatch[];
  score?: number;
  notes?: string[];
}

export interface LocatorFilterState {
  ids: Set<number>;
  count: number;
  rev?: number;
}

export interface NodeFingerprint {
  role: string;
  name: string;
  text: string;
  test_id: string;
  native_id: string;
}

export interface TreeRow {
  node: InspectorNode;
  depth: number;
  hasChildren: boolean;
  expanded: boolean;
}

export interface Point {
  x: number;
  y: number;
}

export interface VisualRect {
  start: Point;
  last: Point;
}

export interface DragState {
  start: Point;
  last: Point;
  startX: number;
  startY: number;
  pointerId: number;
  moved: boolean;
  visual: boolean;
}

export interface SceneColumn {
  name: string;
  platform?: string;
}

export interface SceneSelector {
  key: string;
  raw: string;
}

export interface ScenePiece {
  name: string;
  index?: number;
  selectors?: SceneSelector[];
}

export interface SceneData {
  path?: string;
  name?: string;
  platforms?: string[];
  columns?: SceneColumn[];
  pieces?: ScenePiece[];
}

export interface SceneDocument {
  path: string;
  revision?: string | null;
  base_revision?: string | null;
  source?: string;
  scene?: SceneData;
  columns?: SceneColumn[];
  diagnostics?: string[];
  has_errors?: boolean;
  [key: string]: unknown;
}

export interface SceneEdit extends SceneDocument {
  edit_id?: string;
  diff?: string;
  column?: string | null;
}

export interface SceneListItem {
  path: string;
  name: string;
  bytes: number;
}

export interface SceneStale {
  expected?: string | null;
  actual?: string | null;
  at?: unknown;
}

export interface VerificationCheck {
  row: string;
  column: string;
  count?: number;
  unique?: boolean;
  error?: string;
}

export interface VerificationResult {
  status?: string;
  checks?: VerificationCheck[];
}

export interface SceneOp {
  kind: string;
  row?: string;
  column?: string;
  locator?: string;
  new_name?: string;
  confirm?: boolean;
  platform?: string;
  [key: string]: unknown;
}

export interface ComposerLocatorInfo {
  count?: number;
  unique?: boolean;
  error?: string;
}

export interface ComposerPrompt {
  kind: 'replace' | 'reload' | 'add_column' | 'ambiguous' | string;
  op?: SceneOp;
  diff?: string;
  platform?: string;
  suggested?: string;
  candidates?: string[];
}

export interface ComposerState {
  rowMode: 'new' | 'existing';
  row: string;
  rowTouched: boolean;
  column: string;
  columnTouched: boolean;
  locator: string;
  locatorTouched: boolean;
  locatorInfo: ComposerLocatorInfo | null;
  locatorSeq: number;
  locatorTimer: number;
  selectionId: number;
  selectionKey: string;
  selectionLabel: string;
  existingFilter: string;
  platform: string;
  platformTouched: boolean;
  message: string;
  messageTone: string;
  prompt: ComposerPrompt | null;
  busy: boolean;
  lastOp: SceneOp | null;
  requestSeq: number;
}

export interface PendingOp {
  op?: SceneOp;
}

export interface UiState {
  panel: string;
  detailsTab: string;
  paletteOpen: boolean;
  paletteIndex: number;
  paletteItems: PaletteCommand[];
  paletteReturnFocus: HTMLElement | null;
  shortcutsOpen: boolean;
  shortcutsReturnFocus: HTMLElement | null;
}

export interface PaletteCommand {
  label: string;
  group: string;
  glyph?: string;
  when?: boolean;
  run: () => void | Promise<void>;
}

export interface InspectorState {
  meta: InspectorMeta | null;
  status: InspectorStatus | null;
  snapshot: Snapshot | null;
  nodeIndex: Map<number, InspectorNode>;
  pollMs: number;
  frozen: boolean;
  freezeInitialized: boolean;
  eventsOk: boolean;
  events: EventSource | null;
  selectedId: number;
  selectedFingerprint: NodeFingerprint | null;
  selectedNode: InspectorNode | null;
  selectionStale: boolean;
  selectionOffscreen: boolean;
  detailsFor: number;
  detailsKey: string;
  detailsSeq: number;
  detailsStale: boolean;
  suggestions: LocatorSuggestion[];
  hoverId: number;
  matchIds: Set<number>;
  matchSource: string;
  locatorFilter: LocatorFilterState | null;
  collapsed: Set<number>;
  filter: string;
  filterTimer: number;
  filterSeq: number;
  rows: TreeRow[];
  pendingRevealId: number;
  scene: SceneDocument | null;
  sceneList: SceneListItem[];
  sceneStale: SceneStale | null;
  renamingRow: string | null;
  verification: VerificationResult | null;
  edit: SceneEdit | null;
  pendingOp: PendingOp | null;
  composer: ComposerState;
  hasFrame: boolean;
  frameNote: string;
  frameTone: string;
  visualMode: boolean;
  visualAuto: boolean;
  visualRect: VisualRect | null;
  visualLocator: string;
  screenshotBusy: boolean;
  screenshotTimer: number;
  screenshotFailures: number;
  toastTimer: number;
  hoverFrame: number;
  drag: DragState | null;
  wheelAt: number;
  statusTimer: number;
  devices: DeviceEntry[];
  ui: UiState;
}

export interface ApiErrorBody {
  code?: string;
  message?: string;
  details?: Record<string, any> | null;
}

export interface ApiEnvelope<T = unknown> {
  ok?: boolean;
  data?: T;
  error?: ApiErrorBody;
}
