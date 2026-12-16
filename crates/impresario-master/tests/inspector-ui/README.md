# Inspector UI suite (Playwright)

Committed browser regression for the embedded Element Inspector SPA
(`crates/impresario-master/src/inspector/assets/`). It runs the real assets
against `mock-server.mjs`, an in-memory implementation of the inspector JSON
API, so it needs no device, workspace or Rust build. This is the RD-6/INS-R14
replacement for the old ignored `target/inspector-smoke/` harness.

## What it covers

- `tests/shell.spec.mjs` — SPA boot, panel tab switching without losing live
  state, Session diagnostics, Scenes panel placement, command palette with
  `Ctrl+K` (filter + theme toggle), `?`/`Escape` shortcuts dialog, `/` search
  focus and `Shift+Esc` clear while the filter is focused.
- `tests/scene-authoring.spec.mjs` — the full dialog-free scene flow: element
  selection seeds locator/row/column, preview → commit → verify, empty-cell
  fill, occupied-cell replacement with the inline confirmation, rename, remove,
  undo, new-scene creation, missing-column and ambiguous-column handling, and
  the "no `prompt()`/`confirm()`, no runtime errors" rule. The single deliberate
  `409 SCENE_CONFIRM_REQUIRED` is counted, not ignored.

`check-ids.mjs` and `check-assets.mjs` keep the static contract checks (every
`byId()` exists, no duplicate HTML ids, D-pad/Flutter/visual-fallback strings)
next to the browser tests.

## Local commands

```sh
cd crates/impresario-master/tests/inspector-ui
npm ci
npx playwright install chromium   # first run only
npm run check                     # syntax + id + asset contract checks
npm test                          # Playwright suite
```

CI runs the same steps in the `inspector UI` job; it is part of the aggregate
`all checks` gate. These are mock-UI checks, not device acceptance.
