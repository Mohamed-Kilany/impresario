// Cross-checks the embedded SPA: every byId(...) reference must exist in the
// HTML, and no HTML id may appear twice.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const suiteDir = path.dirname(fileURLToPath(import.meta.url));
const assets = process.env.INSPECTOR_UI_ASSETS_DIR
  ? path.resolve(process.env.INSPECTOR_UI_ASSETS_DIR)
  : path.resolve(suiteDir, '..', '..', 'src', 'inspector', 'assets');
const js = fs.readFileSync(path.join(assets, 'app.js'), 'utf8');
const html = fs.readFileSync(path.join(assets, 'index.html'), 'utf8');

// Accept either quote style because the Vite/esbuild bundle normalizes string
// literals to double quotes while the TypeScript source uses single quotes.
const refs = new Set([...js.matchAll(/byId\(['"]([^'"]+)['"]\)/g)].map((match) => match[1]));
const htmlIds = new Set([...html.matchAll(/id="([^"]+)"/g)].map((match) => match[1]));
const missing = [...refs].filter((id) => !htmlIds.has(id));
const duplicates = [...html.matchAll(/id="([^"]+)"/g)]
  .map((match) => match[1])
  .filter((id, index, all) => all.indexOf(id) !== index);

console.log('byId refs:', refs.size, '| html ids:', htmlIds.size);
console.log('missing in html:', missing);
console.log('duplicate html ids:', [...new Set(duplicates)]);

if (missing.length || duplicates.length) process.exit(1);
