/*
 * Mock of the inspector JSON API for the committed Playwright suite.
 * It serves the real embedded assets but keeps every scene in memory, so the
 * test never touches the workspace or a device. Shapes follow
 * crates/impresario-master/src/inspector/{api,scene}.rs closely enough for the
 * SPA.
 */

import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const SUITE_DIR = path.dirname(fileURLToPath(import.meta.url));
const ROOT = process.env.INSPECTOR_UI_REPO_ROOT
  ? path.resolve(process.env.INSPECTOR_UI_REPO_ROOT)
  : path.resolve(SUITE_DIR, '..', '..', '..', '..');
const ASSETS = process.env.INSPECTOR_UI_ASSETS_DIR
  ? path.resolve(process.env.INSPECTOR_UI_ASSETS_DIR)
  : path.join(ROOT, 'crates', 'impresario-master', 'src', 'inspector', 'assets');

const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
  'base64'
);

function clone(value) {
  return JSON.parse(JSON.stringify(value));
}

function baseScene(path, name, columns, pieces) {
  return {
    path,
    name,
    revision: 'rev-1',
    columns,
    pieces,
  };
}

function scenarioDefault() {
  return baseScene('Smoke.scene', 'Smoke', [
    { name: 'android', platform: 'android' },
    { name: 'tizen', platform: 'tizen' },
  ], [
    { name: 'NowPlaying', index: 0, selectors: [{ key: 'android', raw: 'role=button[name="Now Playing"]' }] },
    { name: 'SearchInput', index: 1, selectors: [] },
  ]);
}

function scenarioMissing() {
  return baseScene('Missing.scene', 'Missing', [
    { name: 'tizen', platform: 'tizen' },
  ], [
    { name: 'NowPlaying', index: 0, selectors: [{ key: 'tizen', raw: 'role=button[name="Now Playing"]' }] },
    { name: 'SearchInput', index: 1, selectors: [] },
  ]);
}

function scenarioAmbiguous() {
  return baseScene('Ambiguous.scene', 'Ambiguous', [
    { name: 'phone', platform: 'android' },
    { name: 'tablet', platform: 'android' },
  ], [
    { name: 'NowPlaying', index: 0, selectors: [{ key: 'android', raw: 'role=button[name="Now Playing"]' }] },
  ]);
}

function sourceOf(scene) {
  const lines = ['Scene: ' + scene.name, 'Platforms: ' + [...new Set(scene.columns.map((c) => c.platform))].join(', '), ''];
  lines.push(['Piece', 'Index', ...scene.columns.map((c) => c.name)].join('\t'));
  for (const piece of scene.pieces) {
    const cells = scene.columns.map((column) => {
      const selector = piece.selectors.find((entry) => entry.key === column.platform);
      return selector ? selector.raw : '';
    });
    lines.push([piece.name, String(piece.index), ...cells].join('\t'));
  }
  return lines.join('\n') + '\n';
}

function documentJson(scene) {
  return {
    path: scene.path,
    revision: scene.revision,
    base_revision: null,
    source: sourceOf(scene),
    scene: {
      path: scene.path,
      name: scene.name,
      platforms: [],
      columns: scene.columns.map((column) => ({ name: column.name, platform: column.platform })),
      pieces: scene.pieces,
    },
    diagnostics: [],
    has_errors: false,
    columns: scene.columns,
  };
}

function createMockInspector() {
  let scenario = 'default';
  let scenes = new Map();
  let edits = new Map();
  let undo = new Map();
  let editSeq = 0;
  let revSeq = 1;
  const requests = [];

  // Literal branches keep scenario selection out of dynamic dispatch: the
  // CodeQL js/unvalidated-dynamic-method-call query flags invoking a callable
  // looked up with the request-controlled scenario name.
  function resetScenario(name) {
    let scene;
    if (name === 'default') scene = scenarioDefault();
    else if (name === 'missing') scene = scenarioMissing();
    else if (name === 'ambiguous') scene = scenarioAmbiguous();
    else throw new Error('unknown scenario');
    scenario = name;
    scenes = new Map();
    edits = new Map();
    undo = new Map();
    scenes.set(scene.path, scene);
    return scene;
  }
  resetScenario('default');

  function error(status, code, message, details) {
    return { status, body: { ok: false, error: { code, message, details: details || null } } };
  }

  function getScene(scenePath) {
    const scene = scenes.get(scenePath);
    if (!scene) {
      const known = [...scenes.keys()].join(', ');
      throw error(404, 'SCENE_IO', 'no scene at ' + scenePath + ' (known: ' + known + ')');
    }
    return scene;
  }

  function findColumn(scene, op) {
    if (op.column) {
      const column = scene.columns.find((candidate) => candidate.name === op.column);
      if (!column) {
        throw error(422, 'SCENE_UNKNOWN_COLUMN', 'the scene has no column \'' + op.column + '\'');
      }
      return column;
    }
    if (!op.platform) {
      throw error(400, 'BAD_REQUEST', 'provide \'op.column\' or \'op.platform\' to choose a column');
    }
    const matches = scene.columns.filter((column) => column.platform === op.platform);
    if (!matches.length) {
      throw error(422, 'MISSING_COLUMN', 'the scene has no column for \'' + op.platform + '\'', {
        platform: op.platform,
        available: scene.columns.map((column) => column.name),
        suggested: op.platform,
      });
    }
    if (matches.length > 1) {
      throw error(422, 'AMBIGUOUS_COLUMN', 'several columns match ' + op.platform, {
        candidates: matches.map((column) => column.name),
      });
    }
    return matches[0];
  }

  function findPiece(scene, name) {
    const piece = scene.pieces.find((candidate) => candidate.name === name);
    if (!piece) {
      throw error(422, 'SCENE_UNKNOWN_ROW', 'the scene has no piece \'' + name + '\'');
    }
    return piece;
  }

  function setCell(piece, column, locator) {
    const existing = piece.selectors.find((entry) => entry.key === column.platform);
    if (existing) existing.raw = locator;
    else piece.selectors.push({ key: column.platform, raw: locator });
  }

  function preview(body) {
    const scene = getScene(body.path);
    if (body.base_revision && body.base_revision !== scene.revision) {
      throw error(409, 'SCENE_CONFLICT', 'the scene changed on disk', {
        expected: body.base_revision,
        actual: scene.revision,
      });
    }
    const op = body.op || {};
    if (op.kind === 'validate') {
      return { validate: true, document: documentJson(scene) };
    }
    const next = clone(scene);
    const diff = [];
    let target = null;
    switch (op.kind) {
      case 'add_column': {
        if (!op.platform) throw error(400, 'BAD_REQUEST', '\'op.platform\' is required for add_column');
        if (next.columns.some((column) => column.platform === op.platform)) {
          throw error(422, 'SCENE_DUPLICATE_COLUMN', 'the scene already has a ' + op.platform + ' column');
        }
        next.columns.push({ name: op.platform, platform: op.platform });
        diff.push('+' + op.platform);
        break;
      }
      case 'add_element': {
        const column = findColumn(next, op);
        if (!op.locator) throw error(400, 'BAD_REQUEST', '\'op.locator\' is required');
        if (next.pieces.some((piece) => piece.name === op.row)) {
          throw error(422, 'SCENE_DUPLICATE_ROW', 'the scene already has a piece \'' + op.row + '\'');
        }
        next.pieces.push({
          name: op.row,
          index: next.pieces.length,
          selectors: [{ key: column.platform, raw: op.locator }],
        });
        target = { row: op.row, column: column.name };
        diff.push('+' + op.row + '  ' + column.name + '="' + op.locator + '"');
        break;
      }
      case 'fill_cell': {
        const column = findColumn(next, op);
        const piece = findPiece(next, op.row);
        if (piece.selectors.some((entry) => entry.key === column.platform)) {
          throw error(422, 'SCENE_CELL_OCCUPIED', '\'' + op.row + '\' already has a locator in \'' + column.name + '\'');
        }
        if (!op.locator) throw error(400, 'BAD_REQUEST', '\'op.locator\' is required');
        setCell(piece, column, op.locator);
        target = { row: op.row, column: column.name };
        diff.push('+' + op.row + '  ' + column.name + '="' + op.locator + '"');
        break;
      }
      case 'replace_cell': {
        const column = findColumn(next, op);
        const piece = findPiece(next, op.row);
        const previous = piece.selectors.find((entry) => entry.key === column.platform);
        if (previous && !op.confirm) {
          const replacement = [
            '--- ' + scene.path,
            '+++ ' + scene.path,
            '@@',
            '-' + op.row + '  ' + column.name + '="' + previous.raw + '"',
            '+' + op.row + '  ' + column.name + '="' + op.locator + '"',
          ].join('\n');
          throw error(409, 'SCENE_CONFIRM_REQUIRED', 'replacing an occupied cell needs confirmation', {
            diff: replacement,
          });
        }
        if (!op.locator) throw error(400, 'BAD_REQUEST', '\'op.locator\' is required');
        setCell(piece, column, op.locator);
        target = { row: op.row, column: column.name };
        diff.push('-' + op.row + '  ' + column.name + '="' + (previous ? previous.raw : '') + '"');
        diff.push('+' + op.row + '  ' + column.name + '="' + op.locator + '"');
        break;
      }
      case 'rename_row': {
        const piece = findPiece(next, op.row);
        if (!op.new_name) throw error(400, 'BAD_REQUEST', '\'op.new_name\' is required');
        if (next.pieces.some((candidate) => candidate.name === op.new_name)) {
          throw error(422, 'SCENE_DUPLICATE_ROW', 'the scene already has a piece \'' + op.new_name + '\'');
        }
        piece.name = op.new_name;
        diff.push('-' + op.row);
        diff.push('+' + op.new_name);
        break;
      }
      case 'remove_row': {
        const index = next.pieces.findIndex((piece) => piece.name === op.row);
        if (index < 0) throw error(422, 'SCENE_UNKNOWN_ROW', 'the scene has no piece \'' + op.row + '\'');
        next.pieces.splice(index, 1);
        diff.push('-' + op.row);
        break;
      }
      default:
        throw error(400, 'BAD_REQUEST', 'unknown scene operation \'' + op.kind + '\'');
    }
    revSeq += 1;
    next.revision = 'rev-' + revSeq;
    editSeq += 1;
    const editId = 'edit-' + editSeq;
    edits.set(editId, { path: next.path, baseRevision: scene.revision, next, op, diff: diff.join('\n'), target });
    return {
      edit_id: editId,
      path: next.path,
      base_revision: scene.revision,
      revision: next.revision,
      column: target ? target.column : null,
      diff: diff.join('\n'),
      source: sourceOf(next),
      scene: next,
      columns: next.columns,
      diagnostics: [],
      has_errors: false,
    };
  }

  function commit(body) {
    const stored = edits.get(body.edit_id);
    if (!stored) throw error(404, 'NOT_FOUND', 'unknown or expired edit \'' + body.edit_id + '\'');
    const scene = getScene(stored.path);
    if (scene.revision !== stored.baseRevision) {
      throw error(409, 'SCENE_CONFLICT', 'the scene changed on disk', {
        expected: stored.baseRevision,
        actual: scene.revision,
      });
    }
    undo.set(scene.path, { previous: clone(scene), committedRevision: stored.next.revision });
    const next = clone(stored.next);
    scenes.set(scene.path, next);
    edits.delete(body.edit_id);
    let verification = { status: 'not_applicable', checks: [] };
    if (stored.target) {
      const piece = next.pieces.find((candidate) => candidate.name === stored.target.row);
      const column = next.columns.find((candidate) => candidate.name === stored.target.column);
      const selector = piece && column
        ? piece.selectors.find((entry) => entry.key === column.platform)
        : null;
      verification = selector
        ? {
          status: 'verified',
          checks: [{ row: stored.target.row, column: stored.target.column, count: 1, unique: true }],
        }
        : {
          status: 'warning',
          checks: [{ row: stored.target.row, column: stored.target.column, count: 0, unique: false }],
        };
    }
    return {
      path: next.path,
      revision: next.revision,
      diff: stored.diff,
      verification,
    };
  }

  function undoScene(body) {
    const scene = getScene(body.path);
    const record = undo.get(scene.path);
    if (!record) throw error(404, 'NOT_FOUND', 'no inspector edit to undo for ' + scene.path);
    revSeq += 1;
    const restored = clone(record.previous);
    restored.revision = 'rev-' + revSeq;
    scenes.set(scene.path, restored);
    undo.delete(scene.path);
    return { path: restored.path, revision: restored.revision };
  }

  function create(body) {
    if (!body.path) throw error(400, 'BAD_REQUEST', '\'path\' is required');
    if (scenes.has(body.path)) throw error(409, 'SCENE_ALREADY_EXISTS', 'scene already exists: ' + body.path);
    const platforms = Array.isArray(body.platforms) ? body.platforms : [];
    const scene = baseScene(
      body.path,
      body.name || body.path.split('/').pop().replace(/\.scene$/i, ''),
      platforms.map((platform) => ({ name: platform, platform })),
      []
    );
    scenes.set(scene.path, scene);
    return { path: scene.path, scene: documentJson(scene) };
  }

  function status() {
    return {
      attached: true,
      device: 'smoke-tv',
      platform: 'android',
      rev: 1,
      nodes: 2,
      settled: true,
      frozen: false,
      readonly: false,
      lease: 'interactive',
      layer: 'native',
      error: null,
    };
  }

  function snapshot() {
    const node = (id, role, name, bounds, testId) => ({
      id,
      parent_id: 0,
      role,
      name,
      text: '',
      value: '',
      label: '',
      description: '',
      placeholder: '',
      test_id: testId || null,
      native_id: null,
      bounds,
      visible_fraction: 1,
      state: {},
      context: 'NATIVE',
      source_path: '',
      raw: {},
      children_hidden_count: 0,
      escapes_clip: false,
      system_ui: false,
      secure: false,
    });
    return {
      rev: 1,
      device_id: 'smoke',
      device_name: 'smoke-tv',
      platform: 'android',
      screen: {
        logical_w: 960,
        logical_h: 540,
        pixel_w: 1920,
        pixel_h: 1080,
        scale: 2,
        rotation: 0,
        safe_insets: { top: 0, bottom: 0, left: 0, right: 0 },
        focus_model: 'dpad',
      },
      nodes: [
        node(1, 'button', 'Play', { x: 100, y: 100, w: 160, h: 48 }),
        node(2, 'textbox', 'Search', { x: 100, y: 200, w: 320, h: 48 }, 'search-field'),
      ],
      degraded: [],
      stats: {},
      settled: true,
    };
  }

  function suggestionsFor(id) {
    if (id === 1) {
      return [
        { locator: 'role=button[name="Play"]', score: 92, stable: true, notes: ['role+name'] },
        { locator: 'testid=play-button', score: 84, stable: true, notes: ['test id'] },
      ];
    }
    return [
      { locator: 'role=textbox[name="Search"]', score: 90, stable: true, notes: ['role+name'] },
      { locator: 'testid=search-field', score: 86, stable: true, notes: ['test id'] },
    ];
  }

  function send(res, statusCode, body, type) {
    const payload = Buffer.isBuffer(body) ? body : Buffer.from(JSON.stringify(body));
    res.writeHead(statusCode, {
      'Content-Type': type || 'application/json; charset=utf-8',
      'Content-Length': payload.length,
      'Cache-Control': 'no-store',
    });
    res.end(payload);
  }

  function sendError(res, wrapped) {
    send(res, wrapped.status, wrapped.body);
  }

  function readBody(req) {
    return new Promise((resolve, reject) => {
      const chunks = [];
      req.on('data', (chunk) => chunks.push(chunk));
      req.on('end', () => {
        if (!chunks.length) return resolve({});
        try {
          resolve(JSON.parse(Buffer.concat(chunks).toString('utf8')));
        } catch (error) {
          reject(error);
        }
      });
      req.on('error', reject);
    });
  }

  function asset(res, file, type) {
    fs.readFile(path.join(ASSETS, file), (error, data) => {
      if (error) return send(res, 404, { ok: false, error: { code: 'NOT_FOUND', message: 'asset not found' } });
      send(res, 200, data, type);
    });
  }

  async function handler(req, res) {
    const url = new URL(req.url, 'http://127.0.0.1');
    const route = url.pathname;
    requests.push({ method: req.method, path: route, search: url.search });
    if (requests.length > 400) requests.shift();

    if (route === '/' || route === '/index.html') {
      return asset(res, 'index.html', 'text/html; charset=utf-8');
    }
    if (route === '/assets/app.js') return asset(res, 'app.js', 'text/javascript; charset=utf-8');
    if (route === '/assets/app.css') return asset(res, 'app.css', 'text/css; charset=utf-8');
    if (route === '/favicon.svg') return asset(res, 'favicon.svg', 'image/svg+xml');

    if (route === '/__test/state') {
      return send(res, 200, {
        scenario,
        scenes: [...scenes.values()],
        edits: [...edits.keys()],
        requests: requests.slice(-80),
      });
    }
    if (route === '/__test/scenario' && req.method === 'POST') {
      try {
        const body = await readBody(req);
        resetScenario(body.name || 'default');
        return send(res, 200, { ok: true, scenario, scenes: [...scenes.values()] });
      } catch {
        return send(res, 400, { ok: false, error: { code: 'BAD_REQUEST', message: 'invalid scenario request' } });
      }
    }

    if (route === '/api/status') {
      return send(res, 200, {
        ok: true,
        data: {
          status: status(),
          frozen: false,
          poll_interval_ms: 500,
          keys: ['ok', 'back', 'up', 'down', 'left', 'right', 'play', 'pause'],
        },
      });
    }
    if (route === '/api/devices') {
      return send(res, 200, {
        ok: true,
        data: {
          devices: [{ name: 'smoke-tv', platform: 'android', type: 'android', attached: true, lease: 'interactive' }],
          attached: 'smoke-tv',
          app: null,
        },
      });
    }
    if (route === '/api/apps') {
      return send(res, 200, {
        ok: true,
        data: {
          apps: [
            {
              name: 'smoke-app',
              description: 'mock app',
              ids: { android: 'com.example.smoke' },
            },
          ],
          current: null,
        },
      });
    }
    if (route === '/api/snapshot') {
      return send(res, 200, { ok: true, data: snapshot() });
    }
    if (route === '/api/screenshot') {
      return send(res, 200, PNG, 'image/png');
    }
    if (route === '/api/events') {
      res.writeHead(200, {
        'Content-Type': 'text/event-stream',
        'Cache-Control': 'no-cache',
        Connection: 'keep-alive',
      });
      res.write('retry: 2000\n\n');
      res.write('event: hello\ndata: ' + JSON.stringify({ status: status() }) + '\n\n');
      const keepAlive = setInterval(() => {
        try { res.write(': keep-alive\n\n'); } catch (error) { /* closed */ }
      }, 15000);
      req.on('close', () => clearInterval(keepAlive));
      return;
    }
    if (route === '/api/node' || route === '/api/node/suggest') {
      const id = Number(url.searchParams.get('id') || '0');
      if (id !== 1 && id !== 2) {
        return sendError(res, error(404, 'NOT_FOUND', 'no node e' + id));
      }
      const node = snapshot().nodes.find((candidate) => candidate.id === id);
      if (route === '/api/node') {
        return send(res, 200, {
          ok: true,
          data: Object.assign({}, node, { ref: 'e' + id, children: 0 }),
        });
      }
      return send(res, 200, {
        ok: true,
        data: { ref: 'e' + id, role: node.role, name: node.name, suggestions: suggestionsFor(id) },
      });
    }
    if (route === '/api/locator/resolve') {
      const locator = url.searchParams.get('locator') || '';
      const known = locator === 'role=button[name="Play"]' || locator === 'role=textbox[name="Search"]';
      const count = known ? 1 : 0;
      return send(res, 200, {
        ok: true,
        data: {
          locator,
          rev: 1,
          count,
          unique: count === 1,
          matches: count ? [{ id: locator.includes('Play') ? 1 : 2, visible: true }] : [],
        },
      });
    }
    if (route === '/api/scenes') {
      return send(res, 200, {
        ok: true,
        data: {
          root: 'scenes',
          scenes: [...scenes.values()].map((scene) => ({
            path: scene.path,
            name: scene.name,
            bytes: sourceOf(scene).length,
          })),
        },
      });
    }
    if (route === '/api/scenes/open') {
      try {
        const scene = getScene(url.searchParams.get('path') || '');
        return send(res, 200, { ok: true, data: documentJson(scene) });
      } catch (wrapped) {
        return sendError(res, wrapped);
      }
    }
    if (route === '/api/scenes/create' && req.method === 'POST') {
      try {
        return send(res, 200, { ok: true, data: create(await readBody(req)) });
      } catch (wrapped) {
        return sendError(res, wrapped);
      }
    }
    if (route === '/api/scenes/preview' || route === '/api/scenes/validate') {
      if (req.method !== 'POST') return send(res, 405, { ok: false, error: { code: 'METHOD', message: 'POST required' } });
      try {
        const result = preview(await readBody(req));
        if (result.validate) {
          return send(res, 200, { ok: true, data: { ok: true, document: result.document } });
        }
        return send(res, 200, { ok: true, data: result });
      } catch (wrapped) {
        if (wrapped && wrapped.body) return sendError(res, wrapped);
        return send(res, 400, { ok: false, error: { code: 'BAD_REQUEST', message: 'invalid scene request' } });
      }
    }
    if (route === '/api/scenes/commit' && req.method === 'POST') {
      try {
        return send(res, 200, { ok: true, data: commit(await readBody(req)) });
      } catch (wrapped) {
        if (wrapped && wrapped.body) return sendError(res, wrapped);
        return send(res, 400, { ok: false, error: { code: 'BAD_REQUEST', message: 'invalid scene request' } });
      }
    }
    if (route === '/api/scenes/undo' && req.method === 'POST') {
      try {
        return send(res, 200, { ok: true, data: undoScene(await readBody(req)) });
      } catch (wrapped) {
        if (wrapped && wrapped.body) return sendError(res, wrapped);
        return send(res, 400, { ok: false, error: { code: 'BAD_REQUEST', message: 'invalid scene request' } });
      }
    }

    return send(res, 404, { ok: false, error: { code: 'NOT_FOUND', message: 'unknown route ' + route } });
  }

  return { server: http.createServer(handler), resetScenario, state: () => ({ scenario, scenes: [...scenes.values()] }) };
}

export { createMockInspector };
