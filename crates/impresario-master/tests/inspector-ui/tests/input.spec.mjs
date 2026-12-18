// Remote input, freeze and read-only lease gating against the mock API.
// Mock UI only: this is not device acceptance.

import { test, expect } from '@playwright/test';
import { boot, expectNoBrowserErrors, mockState, startMock, watchPage } from './support.mjs';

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
  harness.mock.resetScenario('default');
});

test('D-pad, keyboard shortcuts, remote keys, type, tap and scroll send mock input', async ({ page, request }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  // Tap without a selection is rejected client-side and sends no input.
  await page.locator('#tap-selected').click();
  await expect(page.locator('#toast')).toHaveText('Select an element in the tree or on the screenshot first.');
  let state = await mockState(request, baseUrl);
  expect(state.calls.input).toEqual([]);

  await page.locator('.dpad button[data-key="right"]').click();
  await expect(page.locator('#input-status')).toHaveText('key right · rev 1');

  // Global keyboard map: Escape=Back, Ctrl+Enter=OK, Ctrl+Arrow=Direction.
  await page.locator('#tree').focus();
  await page.keyboard.press('Escape');
  await expect(page.locator('#input-status')).toHaveText('key back · rev 1');
  await page.keyboard.press('Control+Enter');
  await expect(page.locator('#input-status')).toHaveText('key ok · rev 1');
  await page.keyboard.press('Control+ArrowRight');
  await expect(page.locator('#input-status')).toHaveText('key right · rev 1');

  await page.locator('#key-select').selectOption('play');
  await page.locator('#send-key').click();
  await expect(page.locator('#input-status')).toHaveText('key play · rev 1');

  // Type without a selection sends the text only.
  await page.locator('#type-text').fill('hi');
  await page.locator('#send-type').click();
  await expect(page.locator('#input-status')).toHaveText('type · rev 1');
  await expect(page.locator('#type-text')).toHaveValue('');

  // Select a node: type and scroll carry its ref, and Enter submits text.
  await page.locator('#tree .tree-row[data-id="1"]').click();
  await expect(page.locator('#tree .tree-row.selected')).toHaveAttribute('data-id', '1');
  await page.locator('#type-text').fill('hello');
  await page.locator('#type-text').press('Enter');
  await expect(page.locator('#input-status')).toHaveText('type · rev 1');
  await expect(page.locator('#type-text')).toHaveValue('');
  await page.locator('#tap-selected').click();
  await expect(page.locator('#input-status')).toHaveText('tap · rev 1');
  await page.locator('#scroll-down').click();
  await expect(page.locator('#input-status')).toHaveText('scroll down · rev 1');

  state = await mockState(request, baseUrl);
  expect(state.calls.input).toEqual([
    { kind: 'key', key: 'right' },
    { kind: 'key', key: 'back' },
    { kind: 'key', key: 'ok' },
    { kind: 'key', key: 'right' },
    { kind: 'key', key: 'play' },
    { kind: 'type', text: 'hi' },
    { kind: 'type', text: 'hello', ref: 'e1' },
    { kind: 'tap', ref: 'e1' },
    { kind: 'scroll', direction: 'down', count: 1, ref: 'e1' },
  ]);
  await expectNoBrowserErrors(issues);
});

test('freeze toggles live updates and blocks input until unfrozen', async ({ page, request }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await page.locator('.freeze-toggle').click();
  await expect(page.locator('#freeze')).toBeChecked();
  await expect(page.locator('#toast')).toHaveText('Frozen. Live updates are paused; the inspector keeps tracking.');
  await expect(page.locator('body')).toHaveClass(/is-frozen/);
  await expect(page.locator('#status-text')).toContainText('frozen');
  for (const selector of [
    '#tap-selected', '#send-key', '#send-type', '#type-text', '#key-select',
    '.dpad button[data-key="right"]', '#scroll-down',
  ]) {
    await expect(page.locator(selector)).toBeDisabled();
  }
  let state = await mockState(request, baseUrl);
  expect(state.calls.freeze).toEqual([{ frozen: true }]);
  expect(state.calls.input).toEqual([]);

  // F resumes live updates and re-enables device input.
  await page.locator('#tree').focus();
  await page.keyboard.press('f');
  await expect(page.locator('#freeze')).not.toBeChecked();
  await expect(page.locator('#toast')).toHaveText('Live updates resumed.');
  await expect(page.locator('body')).not.toHaveClass(/is-frozen/);
  for (const selector of ['#tap-selected', '#send-key', '#send-type', '#type-text', '.dpad button[data-key="right"]']) {
    await expect(page.locator(selector)).toBeEnabled();
  }
  await page.locator('.dpad button[data-key="right"]').click();
  await expect(page.locator('#input-status')).toHaveText('key right · rev 1');

  state = await mockState(request, baseUrl);
  expect(state.calls.freeze).toEqual([{ frozen: true }, { frozen: false }]);
  expect(state.calls.input).toEqual([{ kind: 'key', key: 'right' }]);
  await expectNoBrowserErrors(issues);
});

test('read-only lease shows the banner and disables input and device mutations', async ({ page, request }) => {
  harness.mock.resetScenario('readonly');
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await expect(page.locator('#attach-status')).toHaveText('Attached · read-only');
  await expect(page.locator('#attach-status')).toHaveClass(/warn/);
  await expect(page.locator('#lease-banner')).toBeVisible();
  await expect(page.locator('#lease-banner')).toHaveText(
    'Read-only: run run-42 owns this device. Inspection continues; input is disabled until it finishes.'
  );
  await expect(page.locator('#status-text')).toContainText('read-only');
  await expect(page.locator('#device-meta')).toContainText('read-only');

  await page.locator('[data-panel-tab="session"]').click();
  await expect(page.locator('#session-status')).toContainText('read-only');
  await expect(page.locator('#session-caps')).toContainText('Input');
  await expect(page.locator('#session-caps')).toContainText('read-only');
  await page.locator('[data-panel-tab="elements"]').click();

  for (const selector of [
    '#tap-selected', '#scroll-up', '#scroll-down', '#scroll-left', '#scroll-right',
    '#send-key', '#send-type', '#type-text', '#key-select',
    '.dpad button[data-key="up"]', '.dpad button[data-key="down"]',
    '.dpad button[data-key="left"]', '.dpad button[data-key="right"]',
    '.dpad button[data-key="ok"]', '.dpad button[data-key="back"]', '.dpad button[data-key="home"]',
    '#app-select', '#app-open', '#app-activate', '#app-terminate', '#app-background',
    '#system-notifications', '#system-settings',
  ]) {
    await expect(page.locator(selector)).toBeDisabled();
  }
  await expect(page.locator('#detach')).toBeEnabled();

  // Inspection still works: the tree stays selectable while input stays off.
  await page.locator('#tree .tree-row[data-id="1"]').click();
  await expect(page.locator('#tree .tree-row.selected')).toHaveAttribute('data-id', '1');

  // Input commands are filtered out of the palette in read-only mode, and
  // closing it sent no device key.
  await page.locator('#tree').focus();
  await page.keyboard.press('Control+k');
  await expect(page.locator('#palette')).toBeVisible();
  await page.locator('#palette-input').fill('Back key');
  await expect(page.locator('#palette-list .palette-item')).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(page.locator('#palette')).toBeHidden();

  const state = await mockState(request, baseUrl);
  expect(state.calls.input).toEqual([]);
  expect(state.calls.freeze).toEqual([]);
  await expectNoBrowserErrors(issues);
});
