// Pins the inspector asset contract that the SPA must keep: D-pad markup and
// bindings, the Flutter semantics banner, widget metadata and the visual
// region fallback. The Rust asset tests cover the same strings; this check
// keeps the browser-facing contract visible next to the Playwright suite.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const suiteDir = path.dirname(fileURLToPath(import.meta.url));
const assets = process.env.INSPECTOR_UI_ASSETS_DIR
  ? path.resolve(process.env.INSPECTOR_UI_ASSETS_DIR)
  : path.resolve(suiteDir, '..', '..', 'src', 'inspector', 'assets');
const read = (file) => fs.readFileSync(path.join(assets, file), 'utf8');
const html = read('index.html');
const js = read('app.js');
const css = read('app.css');
const checks = [
  ['dpad markup', html.includes('class="dpad"')],
  ['dpad keys', ['up', 'down', 'left', 'right', 'ok', 'back'].every((key) => html.includes('data-key="' + key + '"'))],
  ['dpad binding', js.includes('.dpad button[data-key]') && js.includes('sendKey(button.dataset.key)')],
  ['dpad back/ok', js.includes("sendKey('back')") && js.includes("sendKey('ok')")],
  ['dpad ctrl arrows', js.includes("sendKey(event.key.slice(5).toLowerCase())")],
  ['fallback keys', js.includes('FALLBACK_KEYS')],
  ['flutter banner markup', html.includes('id="flutter-banner"') && html.includes('class="banner warn" role="status" hidden')],
  ['flutter banner logic', js.includes('state.snapshot.degraded') && js.includes("'FLUTTER_SEMANTICS_OFF'") && js.includes("byId('flutter-banner')") && js.includes('Impresario.ensureSemantics()')],
  ['widget metadata', js.includes('node.widget_type') && js.includes('node.widget_key') && js.includes('node.source_location')],
  ['region markup', html.includes('id="region-toggle"') && html.includes('id="visual-banner"') && html.includes('aria-pressed="false"')],
  ['region logic', js.includes('/api/visual/region') && js.includes('visualTreeUnavailable') && js.includes('syncVisualFallback') && js.includes('region= locator') && js.includes('TASK-3') && js.includes('frameToneOf')],
  ['region style', css.includes('.result.warn')],
];
let failed = 0;
for (const [name, ok] of checks) {
  console.log((ok ? 'ok   ' : 'FAIL ') + name);
  if (!ok) failed += 1;
}
console.log(failed ? 'FAILED: ' + failed + ' asset contract(s)' : 'PASS: asset test contract preserved');
process.exit(failed ? 1 : 0);
