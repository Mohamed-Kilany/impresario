// Preact components for the inspector's dynamic regions. The static shell
// lives in index.html so the accessibility and asset contracts stay stable;
// the lists, tree, locator result and scene table are rendered by Preact from
// the TypeScript state owned by main.ts.

import { Fragment, render } from 'preact';
import { useRef } from 'preact/hooks';
import type {
  LocatorMatch,
  LocatorSuggestion,
  PaletteCommand,
  SceneColumn,
  ScenePiece,
  TreeRow,
} from './types';

// ---------------------------------------------------------------------------
// Tree
// ---------------------------------------------------------------------------

export interface TreeViewProps {
  rows: TreeRow[];
  start: number;
  end: number;
  totalHeight: number;
  offsetY: number;
  selectedId: number;
  hoverId: number;
  matchIds: Set<number>;
  emptyMessage: string;
  onToggle: (id: number) => void;
  onSelect: (id: number) => void;
  onHover: (id: number) => void;
}

interface TreeRowItemProps {
  row: TreeRow;
  selectedId: number;
  hoverId: number;
  matchIds: Set<number>;
  onToggle: (id: number) => void;
  onSelect: (id: number) => void;
  onHover: (id: number) => void;
}

function TreeRowItem(props: TreeRowItemProps) {
  const { row, selectedId, hoverId, matchIds, onToggle, onSelect, onHover } = props;
  const node = row.node;
  const name = node.name || node.text || node.label || node.placeholder || node.value || '';
  const displayName = name.length > 90 ? name.slice(0, 90) + '…' : name;
  const classes = ['tree-row'];
  if (node.id === selectedId) classes.push('selected');
  if (node.id === hoverId) classes.push('hover');
  if (matchIds.has(node.id)) classes.push('match');
  if (node.visible_fraction === 0) classes.push('offscreen');

  const badges: { text: string; tone?: string }[] = [];
  if (node.state && node.state.focused) badges.push({ text: 'focus', tone: 'focused' });
  if (node.state && node.state.selected) badges.push({ text: 'selected', tone: 'selected' });
  if (node.state && node.state.checked === true) badges.push({ text: 'checked' });
  if (node.state && node.state.disabled) badges.push({ text: 'disabled', tone: 'disabled' });
  if (node.secure) badges.push({ text: 'secure' });
  if (node.children_hidden_count) badges.push({ text: '+' + node.children_hidden_count });

  const bounds = node.bounds
    ? Math.round(node.bounds.x) + ',' + Math.round(node.bounds.y) + ' ' +
      Math.round(node.bounds.w) + 'x' + Math.round(node.bounds.h)
    : '';
  const title = [
    'e' + node.id,
    node.role || 'generic',
    node.name || node.text || '',
    node.test_id ? 'testid=' + node.test_id : '',
    bounds,
  ].filter(Boolean).join('  ');

  return (
    <div
      class={classes.join(' ')}
      role="treeitem"
      aria-level={row.depth + 1}
      aria-selected={node.id === selectedId ? 'true' : 'false'}
      aria-expanded={row.hasChildren ? (row.expanded ? 'true' : 'false') : undefined}
      tabIndex={-1}
      data-id={String(node.id)}
      style={{ paddingLeft: (6 + row.depth * 14) + 'px' }}
      title={title}
      onClick={(event) => {
        event.stopPropagation();
        onSelect(node.id);
      }}
      onDblClick={(event) => {
        event.stopPropagation();
        onToggle(node.id);
      }}
      onMouseEnter={() => onHover(node.id)}
      onMouseLeave={() => onHover(0)}
    >
      <span
        class="twisty"
        onClick={row.hasChildren ? (event) => {
          event.stopPropagation();
          onToggle(node.id);
        } : undefined}
      >{row.hasChildren ? (row.expanded ? '▾' : '▸') : '·'}</span>
      <span class="role">{node.role || 'generic'}</span>
      <span class="name" title={name}>{displayName}</span>
      {badges.length ? (
        <span class="badges">
          {badges.map((badge, index) => (
            <span key={index} class={'badge' + (badge.tone ? ' ' + badge.tone : '')}>{badge.text}</span>
          ))}
        </span>
      ) : null}
      <span class="ref">{'e' + node.id}</span>
    </div>
  );
}

export function TreeView(props: TreeViewProps) {
  if (!props.rows.length) {
    return <div class="tree-empty">{props.emptyMessage}</div>;
  }
  const visible: TreeRow[] = [];
  for (let index = props.start; index < props.end; index += 1) {
    const row = props.rows[index];
    if (row) visible.push(row);
  }
  return (
    <>
      <div class="tree-spacer" style={{ height: props.totalHeight + 'px' }} />
      <div class="tree-layer" style={{ transform: 'translateY(' + props.offsetY + 'px)' }}>
        {visible.map((row) => (
          <TreeRowItem
            key={row.node.id}
            row={row}
            selectedId={props.selectedId}
            hoverId={props.hoverId}
            matchIds={props.matchIds}
            onToggle={props.onToggle}
            onSelect={props.onSelect}
            onHover={props.onHover}
          />
        ))}
      </div>
    </>
  );
}

export function renderTreeView(parent: HTMLElement, props: TreeViewProps): void {
  render(<TreeView {...props} />, parent);
}

// ---------------------------------------------------------------------------
// Command palette
// ---------------------------------------------------------------------------

export interface PaletteListProps {
  items: PaletteCommand[];
  activeIndex: number;
  query: string;
  onRun: (index: number) => void;
}

export function PaletteList(props: PaletteListProps) {
  if (!props.items.length) {
    return <div class="palette-empty">No commands match “{props.query}”.</div>;
  }
  return (
    <>
      {props.items.map((command, index) => (
        <button
          key={command.label + '|' + command.group}
          type="button"
          class={'palette-item' + (index === props.activeIndex ? ' is-active' : '')}
          role="option"
          aria-selected={index === props.activeIndex ? 'true' : 'false'}
          onClick={() => props.onRun(index)}
        >
          <span class="glyph">{command.glyph || '•'}</span>
          <span class="label">{command.label}</span>
          <span class="group">{command.group}</span>
        </button>
      ))}
    </>
  );
}

export function renderPaletteList(parent: HTMLElement, props: PaletteListProps): void {
  render(<PaletteList {...props} />, parent);
}

// ---------------------------------------------------------------------------
// Locator result and match list
// ---------------------------------------------------------------------------

export interface LocatorResultViewProps {
  summary: [string, string][];
  matches?: LocatorMatch[] | null;
  onSelectMatch: (match: LocatorMatch) => void;
}

export function LocatorResultView(props: LocatorResultViewProps) {
  const matches = props.matches || [];
  return (
    <>
      <div class="result-summary">
        {props.summary.map(([label, tone], index) => (
          <span key={index} class={'result-chip' + (tone ? ' ' + tone : '')}>{label}</span>
        ))}
      </div>
      {matches.length ? (
        <div class="match-list">
          {matches.map((match, index) => {
            const rawRef = String(match.id);
            const ref = rawRef.startsWith('e') ? rawRef : 'e' + rawRef;
            return (
              <button
                key={rawRef + ':' + index}
                type="button"
                class="match-link"
                onClick={() => props.onSelectMatch(match)}
              >
                <span class="ref">{ref}</span>
                <span class="role">{match.role || 'node'}</span>
                <span class="name">{(match.name || '') + (match.visible ? '' : ' · offscreen')}</span>
              </button>
            );
          })}
        </div>
      ) : null}
    </>
  );
}

export function renderLocatorResultView(parent: HTMLElement, props: LocatorResultViewProps): void {
  render(<LocatorResultView {...props} />, parent);
}

function LocatorMessage(props: { text: string }) {
  return <Fragment>{props.text}</Fragment>;
}

export function renderLocatorMessage(parent: HTMLElement, tone: string, text: string): void {
  parent.className = 'result ' + tone;
  render(<LocatorMessage text={text} />, parent);
}

export function clearLocatorResult(parent: HTMLElement): void {
  render(null, parent);
}

// ---------------------------------------------------------------------------
// Ranked locator suggestions (details panel and composer)
// ---------------------------------------------------------------------------

export interface SuggestionsProps {
  suggestions: LocatorSuggestion[];
  selectedId: number;
  onPick: (suggestion: LocatorSuggestion) => void;
  onCopy: (suggestion: LocatorSuggestion) => void;
}

export function SuggestionsView(props: SuggestionsProps) {
  if (!props.suggestions.length) {
    return (
      <Fragment>
        {props.selectedId
          ? 'No ranked locator candidates for this element.'
          : 'Select an element to rank locator candidates.'}
      </Fragment>
    );
  }
  return (
    <Fragment>
      {props.suggestions.map((suggestion, index) => (
        <div key={index} class="suggestion-row">
          <button
            type="button"
            class="suggestion"
            title={(suggestion.notes || []).join('; ')}
            onClick={() => props.onPick(suggestion)}
          >
            <span class="score">{String(index + 1).padStart(2, '0')}</span>
            <code>{suggestion.locator}</code>
            <span class={'score ' + (suggestion.stable ? 'stable' : 'fragile')}>
              {suggestion.score + ' · ' + (suggestion.stable ? 'stable' : 'fragile')}
            </span>
          </button>
          <button
            type="button"
            class="button button-secondary small copy"
            onClick={() => props.onCopy(suggestion)}
          >Copy</button>
        </div>
      ))}
    </Fragment>
  );
}

export function renderSuggestionsView(parent: HTMLElement, props: SuggestionsProps): void {
  render(<SuggestionsView {...props} />, parent);
}

export function clearSuggestionsView(parent: HTMLElement): void {
  render(null, parent);
}

export interface ComposerSuggestionsProps {
  suggestions: LocatorSuggestion[];
  selectedId: number;
  onPick: (suggestion: LocatorSuggestion) => void;
}

export function ComposerSuggestionsView(props: ComposerSuggestionsProps) {
  if (!props.suggestions.length) {
    if (props.selectedId) return <Fragment>No ranked candidates for this element.</Fragment>;
    return null;
  }
  return (
    <Fragment>
      {props.suggestions.slice(0, 5).map((suggestion, index) => (
        <button
          key={index}
          type="button"
          class="composer-suggestion"
          title={(suggestion.notes || []).join('; ')}
          onClick={() => props.onPick(suggestion)}
        >
          <code>{suggestion.locator}</code>
          <span class={'score' + (suggestion.stable ? ' stable' : ' fragile')}>
            {suggestion.score + ' · ' + (suggestion.stable ? 'stable' : 'fragile')}
          </span>
        </button>
      ))}
    </Fragment>
  );
}

export function renderComposerSuggestionsView(parent: HTMLElement, props: ComposerSuggestionsProps): void {
  render(<ComposerSuggestionsView {...props} />, parent);
}

// ---------------------------------------------------------------------------
// Scene composer: rows, columns
// ---------------------------------------------------------------------------

export interface ComposerRowsProps {
  allCount: number;
  pieces: ScenePiece[];
  activeRow: string;
  column: SceneColumn | null;
  selectorFor: (piece: ScenePiece, platform?: string) => string;
  onSelect: (name: string) => void;
}

export function ComposerRowsView(props: ComposerRowsProps) {
  if (!props.pieces.length) {
    return (
      <Fragment>
        {props.allCount ? 'No matching pieces.' : 'No pieces in this scene yet.'}
      </Fragment>
    );
  }
  return (
    <Fragment>
      {props.pieces.map((piece) => {
        const raw = props.column ? props.selectorFor(piece, props.column.platform) : '';
        return (
          <button
            key={piece.name}
            type="button"
            class={'composer-row' + (piece.name === props.activeRow ? ' is-active' : '')}
            role="option"
            aria-selected={piece.name === props.activeRow ? 'true' : 'false'}
            onClick={() => props.onSelect(piece.name)}
          >
            <span class="composer-row-name">{piece.name}</span>
            <span class="composer-row-meta">
              {'#' + (piece.index || 0) + (props.column ? (raw ? ' · filled' : ' · empty') : '')}
            </span>
          </button>
        );
      })}
    </Fragment>
  );
}

export function renderComposerRowsView(parent: HTMLElement, props: ComposerRowsProps): void {
  render(<ComposerRowsView {...props} />, parent);
}

export interface ComposerColumnsProps {
  columns: SceneColumn[];
  activeColumn: string;
  composerPlatformValue: string;
  showPlatformSelect: boolean;
  platforms: string[];
  hint: string;
  addPlatform: string;
  onSelectColumn: (name: string) => void;
  onPlatformChange: (value: string) => void;
  onAddColumn: (platform: string) => void;
}

export function ComposerColumnsView(props: ComposerColumnsProps) {
  return (
    <Fragment>
      {props.columns.length ? (
        <div class="column-chips">
          {props.columns.map((column) => (
            <button
              key={column.name}
              type="button"
              class={'column-chip' + (column.name === props.activeColumn ? ' is-active' : '')}
              title={column.platform || ''}
              aria-pressed={column.name === props.activeColumn ? 'true' : 'false'}
              onClick={() => props.onSelectColumn(column.name)}
            >{column.name}</button>
          ))}
        </div>
      ) : null}
      {props.showPlatformSelect ? (
        <select
          id="composer-platform"
          aria-label="Platform for column resolution"
          onChange={(event) => props.onPlatformChange(event.currentTarget.value)}
        >
          <option value="" selected={props.composerPlatformValue === ''}>Choose a platform</option>
          {props.platforms.map((value) => (
            <option key={value} value={value} selected={value === props.composerPlatformValue}>{value}</option>
          ))}
        </select>
      ) : null}
      <div class="composer-column-hint muted">{props.hint}</div>
      {props.addPlatform ? (
        <button
          type="button"
          class="button button-secondary small"
          onClick={() => props.onAddColumn(props.addPlatform)}
        >{'Add ' + props.addPlatform + ' column'}</button>
      ) : null}
    </Fragment>
  );
}

export function renderComposerColumnsView(parent: HTMLElement, props: ComposerColumnsProps): void {
  render(<ComposerColumnsView {...props} />, parent);
}

// ---------------------------------------------------------------------------
// Scene table
// ---------------------------------------------------------------------------

export interface SceneTableProps {
  hasScene: boolean;
  hasColumns: boolean;
  columns: SceneColumn[];
  pieces: ScenePiece[];
  renamingRow: string | null;
  composerRow: string;
  composerColumn: string;
  editColumn: string | null;
  selectorFor: (piece: ScenePiece, platform?: string) => string;
  onSelectCell: (row: string, column: string, raw: string) => void;
  onRenameStart: (name: string) => void;
  onRenameCommit: (oldName: string, value: string) => void;
  onRenameCancel: () => void;
  onRemove: (name: string) => void;
}

export function SceneTable(props: SceneTableProps) {
  const renameInput = useRef<HTMLInputElement>(null);
  if (!props.hasScene) {
    return <Fragment>Open a scene to see its rows.</Fragment>;
  }
  if (!props.hasColumns) {
    return <Fragment>This scene has no platform columns. Add one in the composer.</Fragment>;
  }
  return (
    <table>
      <thead>
        <tr>
          <th>Piece</th>
          <th>Index</th>
          {props.columns.map((column) => (
            <th key={column.name} title={column.platform || ''}>{column.name}</th>
          ))}
          <th><span class="sr-only">Row actions</span></th>
        </tr>
      </thead>
      <tbody>
        {!props.pieces.length ? (
          <tr>
            <td colSpan={props.columns.length + 3} class="empty-cell">
              No pieces yet. Select an element and preview a new row.
            </td>
          </tr>
        ) : null}
        {props.pieces.map((piece) => (
          <tr key={piece.name}>
            <td>
              {props.renamingRow === piece.name ? (
                <Fragment>
                  <input
                    class="row-rename"
                    value={piece.name}
                    aria-label="New piece name"
                    ref={renameInput}
                    onKeyDown={(event) => {
                      if (event.key === 'Enter') {
                        event.preventDefault();
                        props.onRenameCommit(piece.name, event.currentTarget.value);
                      } else if (event.key === 'Escape') {
                        props.onRenameCancel();
                      }
                    }}
                  />
                  <button
                    type="button"
                    class="button button-primary small row-action"
                    onClick={() => props.onRenameCommit(
                      piece.name,
                      renameInput.current ? renameInput.current.value : piece.name,
                    )}
                  >Save</button>
                  <button
                    type="button"
                    class="button button-secondary small row-action"
                    onClick={props.onRenameCancel}
                  >Cancel</button>
                </Fragment>
              ) : (
                <code>{piece.name}</code>
              )}
            </td>
            <td>{String(piece.index || 0)}</td>
            {props.columns.map((column) => {
              const raw = props.selectorFor(piece, column.platform);
              const classes = ['cell'];
              if (!raw) classes.push('empty-cell');
              if (props.composerRow === piece.name && props.composerColumn === column.name) {
                classes.push('picked');
              }
              if (props.editColumn === column.name) classes.push('pending');
              return (
                <td
                  key={column.name}
                  class={classes.join(' ')}
                  title={raw || 'Empty cell — select an element, then click to fill'}
                  onClick={() => props.onSelectCell(piece.name, column.name, raw)}
                >{raw || '—'}</td>
              );
            })}
            <td class="row-actions">
              <button
                type="button"
                class="button button-secondary small row-action"
                onClick={() => props.onRenameStart(piece.name)}
              >Rename</button>
              <button
                type="button"
                class="button button-secondary small row-action danger-text"
                onClick={() => props.onRemove(piece.name)}
              >Remove</button>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function renderSceneTableView(parent: HTMLElement, props: SceneTableProps): void {
  render(<SceneTable {...props} />, parent);
}
