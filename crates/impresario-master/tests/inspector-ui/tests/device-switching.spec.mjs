// Device-first sessions and app switching against the mock API: attach/detach,
// platform-filtered app lists, attach failure + retry, the Tizen/webOS
// APP_SWITCH_REQUIRES_ATTACH re-attach path (including failure recovery),
// Android in-session app control and supported system actions.
// Mock UI only: this is not device acceptance.

import { test, expect } from '@playwright/test';
import { expectNoBrowserErrors, mockState, startMock, watchPage } from './support.mjs';

let harness;
let baseUrl;

test.beforeAll(async () => {
  harness = await startMock();
  baseUrl = harness.baseUrl;
});

test.afterAll(async () => {
  await harness.close();
});

test.beforeEach(() => {
  harness.mock.resetScenario('switching');
});

async function bootDetached(page, issues) {
  await page.goto(baseUrl);
  await expect(page.locator('#device-select option')).toHaveCount(2);
  await expect(page.locator('#attach-status')).toHaveText('Disconnected');
  await expect(page.locator('#topbar-device')).toHaveText('No device');
  await expect(page.locator('#tree .tree-row')).toHaveCount(0);
  await expect(page.locator('#stage-empty')).toBeVisible();
  await expect(page.locator('#attach')).toBeEnabled();
  await expect(page.locator('#detach')).toBeDisabled();
  await expect(page.locator('#app-open')).toBeDisabled();
  await expect.poll(() => issues.expectedNoSnapshot).toBe(1);
}

async function appOptions(page) {
  return page.locator('#app-select option').evaluateAll((options) => options.map((option) => option.value));
}

test('device-first attach filters apps by platform, renders the session and detaches', async ({ page, request }) => {
  const issues = await watchPage(page);
  await bootDetached(page, issues);

  await page.locator('#device-select').selectOption('pixel-phone');
  await expect(page.locator('#app-select option')).toHaveCount(2);
  expect(await appOptions(page), 'Android shows only Android apps').toEqual(['', 'smoke-app']);

  await page.locator('#device-select').selectOption('living-room-tv');
  await expect(page.locator('#app-select option')).toHaveCount(3);
  expect(await appOptions(page), 'Tizen shows only Tizen apps').toEqual(['', 'stc-tv', 'youtube']);

  await page.locator('#app-select').selectOption('stc-tv');
  await page.locator('#attach').click();
  await expect(page.locator('#attach-status')).toHaveText('Attached');
  await expect(page.locator('#topbar-device')).toHaveText('living-room-tv');
  await expect(page.locator('#topbar-app')).toHaveText('stc-tv');
  await expect(page.locator('#toast')).toHaveText('Attached to living-room-tv with stc-tv.');
  await expect(page.locator('#attach')).toBeDisabled();
  await expect(page.locator('#detach')).toBeEnabled();
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expect(page.locator('#stage-empty')).toBeHidden();
  await expect(page.locator('#device-meta')).toContainText('living-room-tv');
  await expect(page.locator('#device-meta')).toContainText('tizen');
  await expect(page.locator('#device-meta')).toContainText('stc-tv');

  // Tizen has no OS background transition and no system panels in the matrix.
  await expect(page.locator('#app-background')).toBeHidden();
  await expect(page.locator('#system-notifications')).toBeHidden();
  await expect(page.locator('#system-settings')).toBeHidden();

  await page.locator('[data-panel-tab="session"]').click();
  await expect(page.locator('#session-status')).toContainText('Attached');
  await expect(page.locator('#session-status')).toContainText('living-room-tv');
  await expect(page.locator('#session-status')).toContainText('tizen');
  await expect(page.locator('#session-status')).toContainText('stc-tv');

  let state = await mockState(request, baseUrl);
  expect(state.calls.attach).toEqual([{ device: 'living-room-tv', app: 'stc-tv' }]);
  expect(state.status).toMatchObject({
    attached: true,
    device: 'living-room-tv',
    platform: 'tizen',
    app: 'stc-tv',
    system_actions: [],
  });

  await page.locator('#detach').click();
  await expect(page.locator('#attach-status')).toHaveText('Disconnected');
  await expect(page.locator('#topbar-device')).toHaveText('No device');
  await expect(page.locator('#toast')).toHaveText('Detached.');
  await expect(page.locator('#attach')).toBeEnabled();
  await expect(page.locator('#detach')).toBeDisabled();
  await expect(page.locator('#tree .tree-row')).toHaveCount(0);
  await expect(page.locator('#stage-empty')).toBeVisible();
  await expect(page.locator('#device-select option').nth(0)).not.toContainText('attached');
  state = await mockState(request, baseUrl);
  expect(state.calls.detach).toHaveLength(1);
  expect(state.status.attached).toBe(false);
  await expectNoBrowserErrors(issues);
});

test('failed attach shows the transport error and the Attach button recovers', async ({ page, request }) => {
  const issues = await watchPage(page);
  await bootDetached(page, issues);

  await page.locator('#device-select').selectOption('living-room-tv');
  await expect(page.locator('#app-select option')).toHaveCount(3);
  await page.locator('#app-select').selectOption('youtube');
  await page.locator('#attach').click();

  await expect(page.locator('#toast')).toContainText(
    "SDB protocol: device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY"
  );
  await expect(page.locator('#toast')).toHaveClass(/error/);
  await expect(page.locator('#attach-status')).toHaveText('Disconnected');
  await expect(page.locator('#attach')).toBeEnabled();
  await expect(page.locator('#detach')).toBeDisabled();
  await expect(page.locator('#tree .tree-row')).toHaveCount(0);
  await expect(page.locator('#stage-empty')).toBeVisible();

  let state = await mockState(request, baseUrl);
  expect(state.calls.attach).toEqual([{ device: 'living-room-tv', app: 'youtube' }]);
  expect(state.status.attached).toBe(false);

  await page.locator('#attach').click();
  await expect(page.locator('#attach-status')).toHaveText('Attached');
  await expect(page.locator('#topbar-app')).toHaveText('youtube');
  await expect(page.locator('#toast')).toHaveText('Attached to living-room-tv with youtube.');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  state = await mockState(request, baseUrl);
  expect(state.calls.attach).toEqual([
    { device: 'living-room-tv', app: 'youtube' },
    { device: 'living-room-tv', app: 'youtube' },
  ]);
  expect(state.status).toMatchObject({
    attached: true,
    device: 'living-room-tv',
    platform: 'tizen',
    app: 'youtube',
  });
  await expect.poll(() => issues.expectedAttachFailures).toBe(1);
  await expectNoBrowserErrors(issues);
});

test('Tizen app switch answers APP_SWITCH_REQUIRES_ATTACH and the SPA re-attaches with recovery', async ({ page, request }) => {
  const issues = await watchPage(page);
  await bootDetached(page, issues);

  await page.locator('#device-select').selectOption('living-room-tv');
  await expect(page.locator('#app-select option')).toHaveCount(3);
  await page.locator('#app-select').selectOption('stc-tv');
  await page.locator('#attach').click();
  await expect(page.locator('#attach-status')).toHaveText('Attached');
  await expect(page.locator('#topbar-app')).toHaveText('stc-tv');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);

  // First switch: /api/app answers 409, then the automatic YouTube attach fails
  // with the same SDB close seen in the live Tizen run.
  await page.locator('#app-select').selectOption('youtube');
  await page.locator('#app-open').click();
  await expect(page.locator('#toast')).toContainText('SDB protocol');
  await expect(page.locator('#toast')).toHaveClass(/error/);
  await expect(page.locator('#attach-status')).toHaveText('Attached');
  await expect(page.locator('#topbar-app')).toHaveText('stc-tv');
  await expect(page.locator('#app-select')).toHaveValue('youtube');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expect.poll(() => issues.expectedAppSwitchConflicts).toBe(1);
  await expect.poll(() => issues.expectedAttachFailures).toBe(1);
  let state = await mockState(request, baseUrl);
  expect(state.calls.app).toEqual([{ app: 'youtube', op: 'launch' }]);
  expect(state.calls.attach).toEqual([
    { device: 'living-room-tv', app: 'stc-tv' },
    { device: 'living-room-tv', app: 'youtube' },
  ]);

  // Retry: the second automatic attach succeeds and the session tracks YouTube.
  await page.locator('#app-open').click();
  await expect(page.locator('#toast')).toHaveText(
    'Re-attached to living-room-tv with youtube (this transport binds one app per session).'
  );
  await expect(page.locator('#topbar-app')).toHaveText('youtube');
  await expect(page.locator('#app-select')).toHaveValue('youtube');
  await expect(page.locator('#session-status')).toContainText('youtube');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expect.poll(() => issues.expectedAppSwitchConflicts).toBe(2);
  state = await mockState(request, baseUrl);
  expect(state.calls.app).toEqual([
    { app: 'youtube', op: 'launch' },
    { app: 'youtube', op: 'launch' },
  ]);
  expect(state.calls.attach).toEqual([
    { device: 'living-room-tv', app: 'stc-tv' },
    { device: 'living-room-tv', app: 'youtube' },
    { device: 'living-room-tv', app: 'youtube' },
  ]);
  expect(state.status).toMatchObject({ attached: true, device: 'living-room-tv', app: 'youtube' });

  // Round trip back to STC TV through Activate: 409 -> attach succeeds directly.
  await page.locator('#app-select').selectOption('stc-tv');
  await page.locator('#app-activate').click();
  await expect(page.locator('#toast')).toHaveText(
    'Re-attached to living-room-tv with stc-tv (this transport binds one app per session).'
  );
  await expect(page.locator('#topbar-app')).toHaveText('stc-tv');
  await expect.poll(() => issues.expectedAppSwitchConflicts).toBe(3);
  state = await mockState(request, baseUrl);
  expect(state.calls.app.at(-1)).toEqual({ app: 'stc-tv', op: 'activate' });
  expect(state.calls.attach.at(-1)).toEqual({ device: 'living-room-tv', app: 'stc-tv' });
  expect(state.status).toMatchObject({ attached: true, device: 'living-room-tv', app: 'stc-tv' });
  await expectNoBrowserErrors(issues);
});

test('Android starts device-first, switches apps in-session and exposes supported system actions', async ({ page, request }) => {
  const issues = await watchPage(page);
  await bootDetached(page, issues);

  await page.locator('#device-select').selectOption('pixel-phone');
  await expect(page.locator('#app-select option')).toHaveCount(2);
  await page.locator('#attach').click();
  await expect(page.locator('#attach-status')).toHaveText('Attached');
  await expect(page.locator('#topbar-device')).toHaveText('pixel-phone');
  await expect(page.locator('#topbar-app')).toHaveText('Device surface');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expect(page.locator('#app-background')).toBeVisible();
  await expect(page.locator('#system-notifications')).toBeVisible();
  await expect(page.locator('#system-settings')).toBeVisible();

  let state = await mockState(request, baseUrl);
  expect(state.calls.attach).toEqual([{ device: 'pixel-phone', app: null }]);
  expect(state.status.system_actions).toEqual(['notifications', 'settings']);

  // Launch from the device surface switches in-session (no re-attach).
  await page.locator('#app-select').selectOption('smoke-app');
  await page.locator('#app-open').click();
  await expect(page.locator('#toast')).toHaveText('Launched smoke-app.');
  await expect(page.locator('#topbar-app')).toHaveText('smoke-app');
  await page.locator('#app-activate').click();
  await expect(page.locator('#toast')).toHaveText('Activated smoke-app.');
  await page.locator('#app-terminate').click();
  await expect(page.locator('#toast')).toHaveText('Terminated smoke-app.');
  await expect(page.locator('#topbar-app')).toHaveText('Device surface');
  await page.locator('#app-background').click();
  await expect(page.locator('#toast')).toHaveText('Sent to the background: smoke-app (system surface now).');
  await page.locator('#system-settings').click();
  await expect(page.locator('#toast')).toHaveText('Opened settings.');
  await page.locator('#system-notifications').click();
  await expect(page.locator('#toast')).toHaveText('Opened notifications.');

  state = await mockState(request, baseUrl);
  expect(state.calls.app).toEqual([
    { app: 'smoke-app', op: 'launch' },
    { app: 'smoke-app', op: 'activate' },
    { app: 'smoke-app', op: 'terminate' },
    { app: 'smoke-app', op: 'background' },
  ]);
  expect(state.calls.system).toEqual([{ action: 'settings' }, { action: 'notifications' }]);
  expect(state.calls.attach).toHaveLength(1);
  expect(state.status).toMatchObject({ attached: true, app: null });

  // No app selected: Home is a pure system key, not an app control.
  await page.locator('#app-select').selectOption('');
  await expect(page.locator('#app-select')).toHaveValue('');
  await page.locator('#app-background').click();
  await expect(page.locator('#input-status')).toHaveText('key home · rev 1');
  state = await mockState(request, baseUrl);
  expect(state.calls.app).toHaveLength(4);
  expect(state.calls.input.at(-1)).toEqual({ kind: 'key', key: 'home' });
  await expectNoBrowserErrors(issues);
});
