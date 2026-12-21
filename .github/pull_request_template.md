# Pull request

<!--
Keep PRs small and single-purpose. Never include credentials, tokens, signing
profiles, device exports or generated build output. CI is the final authority;
describe what ran, not what should have run.
-->

## Summary

- Task/decision ID(s):
- Change type: `feature` / `fix` / `docs` / `chore` / `security`
- Affected surfaces: Rust / inspector / connector / Android / Apple / Flutter / editor / docs

## Verification

- [ ] Rust gates are covered by CI (`rustfmt`, `clippy`, workspace tests, `proto`, Windows CLI/connector)
- [ ] Inspector: SPA `check`/`build` committed assets + `inspector-ui` Playwright/axe/visual suite (mock UI, not device acceptance)
- [ ] Editor: `npm run check` and tests (Node 24+; extension host if changed)
- [ ] Android: JVM tests and APK assembly
- [ ] Apple: `swift build` and `swift test` (Xcode targets are unsigned CI only)
- [ ] Flutter: package and example format/analyze/test
- [ ] Device evidence recorded below, or marked N/A

Device evidence (platform, run ID, path under `target/device-setup/` or `ai/workspace/reports/`):

## Safety and evidence

- [ ] No secrets, tokens, keys, signing profiles or TV credentials
- [ ] Proto/scene/locator changes are additive; existing files still parse
- [ ] New deliberate deviation is recorded as an `I-nn` decision
- [ ] Device claims are backed by the reported run; unrun work is marked unverified
- [ ] Inspector scene changes keep the flow dialog-free (no `prompt()`/`confirm()`)

## Reviewer notes

<!-- Known limitations, follow-ups, or the part that deserves the closest read. -->
