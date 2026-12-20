# Inspector UI suite (Playwright)

Committed browser regression for the embedded Element Inspector SPA
(`crates/impresario-master/src/inspector/assets/`). Those assets are generated
by Vite from the TypeScript + Preact source in `crates/impresario-master/spa/`;
edit `spa/` and run `npm run build` instead of hand-editing the generated
`app.js`/`index.html`. The suite runs the real assets against `mock-server.mjs`,
an in-memory implementation of the inspector JSON API, so it needs no device,
workspace or Rust build. This is the RD-6/INS-R14 replacement for the old
ignored `target/inspector-smoke/` harness.

## What it covers

- `tests/shell.spec.mjs` — SPA boot, panel tab switching without losing live
  state, Session diagnostics, Scenes panel placement, command palette with
  `Ctrl+K` (filter + theme toggle), `?`/`Escape` shortcuts dialog, `/` search
  focus and `Shift+Esc` clear while the filter is focused.
- `tests/device-switching.spec.mjs` — the mock device-first and app-switching
  flows: platform-filtered app lists, attach/detach with session rendering,
  a deliberate attach `503` (`SDB protocol ... before OKAY`) followed by
  Attach-button recovery, the Tizen `409 APP_SWITCH_REQUIRES_ATTACH` answer
  leading to an automatic `/api/attach` re-attach (with a failed first attempt
  and retry, then a round trip back), Android in-session
  Launch/Activate/Terminate/Home, supported Notifications/Settings actions, and
  the no-app Home remote-key path. Mock UI only, not device acceptance.
- `tests/input.spec.mjs` — D-pad buttons, the global keyboard map (`Escape`,
  `Ctrl+Enter`, `Ctrl+Arrow`), remote-key select, type with/without a node ref
  and Enter submit, tap and scroll refs, client-side rejection with no
  selection, freeze/unfreeze via the toggle and `F` key with input disabled
  while frozen, and the read-only lease banner/disabled controls/palette
  filtering. No device input is sent while gated.
- `tests/flutter-bridge.spec.mjs` — the Flutter Layer B host hint: the mock
  `flutter` scenario reports `layer: "b"` and `bridge_endpoint`, and the test
  checks the device card and Session tab show both; the default Layer A
  session shows no bridge hint. Mock UI only, not device acceptance.
- `tests/locators.spec.mjs` — the Locators tab ranked suggestions,
  resolve/verify/clear, match highlighting on the tree, invalid-locator `422`
  errors, and the element filter running a locator (including invalid grammar).
- `tests/scene-authoring.spec.mjs` — the full dialog-free scene flow: element
  selection seeds locator/row/column, preview → commit → verify, empty-cell
  fill, occupied-cell replacement with the inline confirmation, rename, remove,
  undo, new-scene creation, missing-column and ambiguous-column handling, and
  the "no `prompt()`/`confirm()`, no runtime errors" rule. The single deliberate
  `409 SCENE_CONFIRM_REQUIRED` is counted, not ignored.
- `tests/accessibility.spec.mjs` — the RD-8 regression: axe (WCAG 2.1 A/AA plus
  best-practice) scans of every panel, the scene table, the command palette and
  the shortcuts dialog in both themes; Tab/Shift+Tab focus trapping, Escape
  close with focus restore, no device input from palette Escape, tablist
  arrow/Home/End navigation, focusable tree rows with `aria-selected` /
  `aria-level` / `aria-expanded`, and RTL-safe (`unicode-bidi: plaintext`)
  names and values. Automated only: no screen-reader (NVDA/VoiceOver) pass is
  claimed.
- `tests/visual.spec.mjs` — the RD-9 visual baselines: the four panels in light
  and dark, the command palette and shortcuts dialog, and the narrow stacked
  layout (top capture plus an inspector element capture). PNG baselines live in
  `tests/visual.spec.mjs-snapshots/` and are generated on the CI
  `ubuntu-latest` runner with the pinned Chromium; non-Linux local runs skip
  them. Animations and reduced motion are disabled, the pointer is parked and
  focus is cleared before each capture.

`mock-server.mjs` keeps in-memory scenarios (`default`, `missing`, `ambiguous`,
`switching`, `readonly`, `flutter`) and records mutation/input call bodies under
`/__test/state` so tests can assert exact `/api/attach`, `/api/app`,
`/api/system`, `/api/detach`, `/api/freeze`, `/api/input` and locator requests.
Deliberate error responses (`404 NO_SNAPSHOT` on detached boot, `503` attach
failure, `409 APP_SWITCH_REQUIRES_ATTACH`, `422 LOCATOR_INVALID`) are counted
in named fields on `watchPage` and must be asserted explicitly by the test that
triggers them; everything else still fails the no-console-error rule.

`check-ids.mjs` and `check-assets.mjs` keep the static contract checks (every
`byId()` exists, no duplicate HTML ids, D-pad/Flutter/visual-fallback strings)
next to the browser tests; the checks accept the double-quoted literals that
esbuild emits in the generated bundle.

## Local commands

```sh
cd crates/impresario-master/spa
npm ci
npm run check                     # strict TypeScript (tsc --noEmit)
npm run build                     # regenerate src/inspector/assets

cd ../tests/inspector-ui
npm ci
npx playwright install chromium   # first run only
npm run check                     # syntax + id + asset contract checks
npm test                          # Playwright suite
```

CI runs the SPA `npm ci`/`npm run check`/`npm run build` steps and fails if the
committed assets drift, then runs the same static checks and Playwright suite
in the `inspector UI` job; it is part of the aggregate `all checks` gate. These
are mock-UI checks, not device acceptance.

## Visual baselines

The committed PNGs are Linux captures because text rasterization differs across
platforms; a Windows or macOS local run skips the visual spec unless
`IMPRESARIO_VISUAL_LOCAL=1` is set, which writes local `-win32`/`-darwin`
captures for inspection only — never commit those. To regenerate the committed
baselines, run the CI workflow manually with `update_visual_baselines` enabled
(`gh workflow run ci.yml -f update_visual_baselines=true`), download the
`inspector-visual-baselines` artifact, commit the updated `-linux.png` files and
rerun CI so the comparison is verified. Baselines are otherwise only regenerated
when a deliberate UI change or a Chromium/runner-image change requires it.
