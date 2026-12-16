// Accessibility regression: automated axe scans (WCAG 2.1 A/AA and
// best-practice) in both themes, plus keyboard/focus/RTL checks that axe
// cannot observe. No assistive-technology (NVDA/VoiceOver) pass is claimed.

import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
  boot,
  expectNoBrowserErrors,
  mockState,
  openScene,
  selectNode,
  startMock,
  watchPage,
} from './support.mjs';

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

const AXE_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'best-practice'];

async function expectAxeClean(page, label) {
  const results = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
  const summary = results.violations.map((violation) => (
    violation.id + ' (' + violation.impact + '): ' +
    violation.nodes.map((node) => node.target.join(' ')).join(', ')
  ));
  expect(summary, label + ' axe violations').toEqual([]);
}

async function activeInside(page, selector) {
  return page.evaluate((target) => {
    const container = document.querySelector(target);
    return Boolean(container && container.contains(document.activeElement));
  }, selector);
}

test('axe scans are clean in both themes across panels and overlays', async ({ page }) => {
  test.setTimeout(180_000);
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await expectAxeClean(page, 'elements (light)');
  await selectNode(page, 1);
  await expectAxeClean(page, 'elements selected (light)');

  for (const panel of ['locators', 'scenes', 'session']) {
    await page.locator(`[data-panel-tab="${panel}"]`).click();
    await expectAxeClean(page, panel + ' (light)');
  }

  await page.locator('[data-panel-tab="scenes"]').click();
  await openScene(page, 'Smoke.scene');
  await page.evaluate(() => { document.getElementById('scene-table-wrap').open = true; });
  await expectAxeClean(page, 'scenes open (light)');

  await page.locator('[data-panel-tab="elements"]').click();
  await page.keyboard.press('Control+k');
  await expectAxeClean(page, 'command palette (light)');
  await page.keyboard.press('Escape');
  await page.keyboard.press('?');
  await expectAxeClean(page, 'shortcuts dialog (light)');
  await page.keyboard.press('Escape');

  // The theme toggle animates colours for 120 ms; scan after the transition.
  await page.locator('#theme-toggle').click();
  await page.waitForTimeout(350);
  await expectAxeClean(page, 'elements (dark)');
  for (const panel of ['locators', 'scenes', 'session']) {
    await page.locator(`[data-panel-tab="${panel}"]`).click();
    await expectAxeClean(page, panel + ' (dark)');
  }
  await page.locator('[data-panel-tab="elements"]').click();
  await page.keyboard.press('Control+k');
  await expectAxeClean(page, 'command palette (dark)');
  await page.keyboard.press('Escape');
  await page.keyboard.press('?');
  await expectAxeClean(page, 'shortcuts dialog (dark)');
  await page.keyboard.press('Escape');

  await expectNoBrowserErrors(issues);
});

test('dialogs trap Tab, close with Escape, restore focus and send no device keys', async ({ page, request }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await page.locator('#palette-open').focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('#palette')).toBeVisible();
  await expect(page.locator('#palette-input')).toBeFocused();
  for (let step = 0; step < 8; step += 1) {
    await page.keyboard.press('Tab');
    expect(await activeInside(page, '#palette'), 'Tab stays inside the palette').toBe(true);
  }
  await page.keyboard.press('Shift+Tab');
  expect(await activeInside(page, '#palette'), 'Shift+Tab stays inside the palette').toBe(true);
  await page.keyboard.press('Escape');
  await expect(page.locator('#palette')).toBeHidden();
  await expect(page.locator('#palette-open')).toBeFocused();
  // The palette Escape used to bubble into the global handler and send Back.
  const state = await mockState(request, baseUrl);
  expect(state.requests.some((request) => request.path === '/api/input'), 'palette Escape sent no device input').toBe(false);

  await page.locator('#shortcuts-open').click();
  await expect(page.locator('#shortcuts')).toBeVisible();
  await expect(page.locator('#shortcuts-close')).toBeFocused();
  for (let step = 0; step < 8; step += 1) {
    await page.keyboard.press('Tab');
    expect(await activeInside(page, '#shortcuts'), 'Tab stays inside the shortcuts dialog').toBe(true);
  }
  await page.keyboard.press('Shift+Tab');
  expect(await activeInside(page, '#shortcuts'), 'Shift+Tab stays inside the shortcuts dialog').toBe(true);
  await page.keyboard.press('Escape');
  await expect(page.locator('#shortcuts')).toBeHidden();
  await expect(page.locator('#shortcuts-open')).toBeFocused();

  await expectNoBrowserErrors(issues);
});

test('tabs, tree selection and RTL text are keyboard-accessible', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await expect(page.locator('h1')).toHaveText('Impresario Inspector');

  // Tablist arrow/Home/End navigation with roving tabindex.
  await page.locator('#tab-elements').click();
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#tab-locators')).toBeFocused();
  await expect(page.locator('#tab-locators')).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('#panel-locators')).toHaveClass(/is-active/);
  await page.keyboard.press('End');
  await expect(page.locator('#tab-session')).toBeFocused();
  await expect(page.locator('#panel-session')).toHaveClass(/is-active/);
  await page.keyboard.press('Home');
  await expect(page.locator('#tab-elements')).toBeFocused();

  // The tree is focusable; arrows/Home/End move and focus the selected row.
  await page.locator('#tree').focus();
  await page.keyboard.press('ArrowDown');
  await expect(page.locator('.tree-row[data-id="1"]')).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('.tree-row[data-id="1"]')).toBeFocused();
  await expect(page.locator('.tree-row[data-id="1"]')).toHaveAttribute('aria-level', '1');
  await page.keyboard.press('ArrowDown');
  await expect(page.locator('.tree-row[data-id="2"]')).toBeFocused();
  await page.keyboard.press('Home');
  await expect(page.locator('.tree-row[data-id="1"]')).toBeFocused();
  await page.keyboard.press('End');
  await expect(page.locator('.tree-row[data-id="2"]')).toBeFocused();

  // RTL-safe text on node names and details/session values.
  await selectNode(page, 1);
  await expect(page.locator('.details dd').first()).toBeVisible();
  const bidi = await page.evaluate(() => ({
    tree: getComputedStyle(document.querySelector('#tree .tree-row .name')).unicodeBidi,
    details: getComputedStyle(document.querySelector('.details dd')).unicodeBidi,
  }));
  expect(bidi.tree).toBe('plaintext');
  expect(bidi.details).toBe('plaintext');
  await page.locator('[data-panel-tab="session"]').click();
  const sessionBidi = await page.evaluate(() => getComputedStyle(document.querySelector('#session-status dd')).unicodeBidi);
  expect(sessionBidi).toBe('plaintext');

  await expectNoBrowserErrors(issues);
});
