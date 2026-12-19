// Flutter Layer B bridge hint: the SPA surfaces the active acquisition layer
// and the resolved bridge endpoint. Mock UI only; this is not device acceptance.

import { test, expect } from '@playwright/test';
import { boot, expectNoBrowserErrors, mockState, startMock, useScenario, watchPage } from './support.mjs';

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

test('shows the Flutter bridge layer and endpoint in the device card and session', async ({ page, request }) => {
  const issues = await watchPage(page);
  await useScenario(request, baseUrl, 'flutter');
  await boot(page, baseUrl);

  await expect(page.locator('#device-meta')).toContainText('Flutter bridge');
  await expect(page.locator('#device-meta')).toContainText('127.0.0.1:7312');

  await page.locator('[data-panel-tab="session"]').click();
  await expect(page.locator('#session-status')).toContainText('Flutter bridge');
  await expect(page.locator('#session-status')).toContainText('Bridge endpoint');
  await expect(page.locator('#session-status')).toContainText('127.0.0.1:7312');

  const state = await mockState(request, baseUrl);
  expect(state.status).toMatchObject({
    attached: true,
    layer: 'b',
    bridge_endpoint: '127.0.0.1:7312',
  });
  await expectNoBrowserErrors(issues);
});

test('does not show a bridge hint for a Layer A session without a bridge', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await expect(page.locator('#device-meta')).toContainText('Accessibility');
  await expect(page.locator('#device-meta')).not.toContainText('Flutter bridge');
  await page.locator('[data-panel-tab="session"]').click();
  await expect(page.locator('#session-status')).toContainText('accessibility');
  await expect(page.locator('#session-status')).not.toContainText('Bridge endpoint');
  await expectNoBrowserErrors(issues);
});
