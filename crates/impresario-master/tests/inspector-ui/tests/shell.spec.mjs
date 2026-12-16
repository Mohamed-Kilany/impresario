// Workspace shell: boot, tabs, panels, command palette, shortcuts dialog.
// These checks run against the real embedded assets and the mock API.

import { test, expect } from '@playwright/test';
import { boot, expectNoBrowserErrors, startMock, watchPage } from './support.mjs';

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

test('boots, switches inspector tabs and keeps the session and scene panels mounted', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  for (const name of ['locators', 'scenes', 'session', 'elements']) {
    await page.locator(`[data-panel-tab="${name}"]`).click();
    await expect(page.locator(`[data-panel="${name}"]`), name + ' panel activates').toHaveClass(/is-active/);
  }
  // Switching tabs must not drop the live snapshot or selection state.
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);

  await page.locator('[data-panel-tab="session"]').click();
  await expect(page.locator('#session-status')).toContainText('Attached');

  await page.locator('[data-panel-tab="scenes"]').click();
  await expect(page.locator('#scene-dock')).toBeVisible();
  const layout = await page.evaluate(() => {
    const dock = document.querySelector('#scene-dock').getBoundingClientRect();
    const panel = document.querySelector('aside.inspector-panel').getBoundingClientRect();
    return { dock, panel, width: innerWidth, height: innerHeight };
  });
  expect(layout.panel.left, 'inspector panel lives in the right column').toBeGreaterThan(layout.width / 2);
  expect(layout.dock.height, 'scene panel fills the inspector panel').toBeGreaterThan(layout.height * 0.5);

  await expectNoBrowserErrors(issues);
});

test('command palette filters and runs a command, and ? opens the shortcuts dialog', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await page.keyboard.press('Control+k');
  await expect(page.locator('#palette')).toBeVisible();
  await page.locator('#palette-input').fill('theme');
  await expect(page.locator('#palette-list .palette-item')).toHaveCount(1);
  const themeBefore = await page.evaluate(() => document.documentElement.dataset.theme);
  await page.locator('#palette-list .palette-item').click();
  await expect(page.locator('#palette')).toBeHidden();
  const themeAfter = await page.evaluate(() => document.documentElement.dataset.theme);
  expect(themeAfter, 'command palette toggles the colour theme').not.toBe(themeBefore);

  await page.keyboard.press('?');
  await expect(page.locator('#shortcuts')).toBeVisible();
  await expect(page.locator('#shortcuts')).toHaveAttribute('aria-modal', 'true');
  await page.keyboard.press('Escape');
  await expect(page.locator('#shortcuts')).toBeHidden();

  await expectNoBrowserErrors(issues);
});

test('search shortcut focuses the element filter and Shift+Esc clears it', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await page.locator('[data-panel-tab="locators"]').click();
  await page.evaluate(() => document.activeElement && document.activeElement.blur());
  await page.keyboard.press('/');
  await expect(page.locator('[data-panel-tab="elements"]')).toHaveClass(/is-active/);
  await expect(page.locator('#tree-filter')).toBeFocused();
  await page.locator('#tree-filter').fill('Play');
  await expect(page.locator('#tree .tree-row')).toHaveCount(1);
  await page.keyboard.press('Shift+Escape');
  await expect(page.locator('#tree-filter')).toHaveValue('');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);

  await expectNoBrowserErrors(issues);
});
