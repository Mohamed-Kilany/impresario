// Locator lab and locator-filtered tree against the mock API: ranked
// suggestions, resolve/verify/clear, match highlighting, and invalid locators.
// Mock UI only: this is not device acceptance.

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

test('Locators tab resolves, verifies, highlights and clears a locator', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await page.locator('#tree .tree-row[data-id="1"]').click();
  await page.locator('[data-panel-tab="locators"]').click();
  await expect(page.locator('#suggestions .suggestion')).toHaveCount(2);
  await expect(page.locator('#suggestions .suggestion').first()).toContainText('role=button[name="Play"]');

  // Picking a suggestion fills the input and resolves it immediately.
  await page.locator('#suggestions .suggestion').first().click();
  await expect(page.locator('#locator-input')).toHaveValue('role=button[name="Play"]');
  await expect(page.locator('#locator-result')).toContainText('1 match');
  await expect(page.locator('#locator-result')).toContainText('unique');
  await expect(page.locator('#locator-result')).toHaveClass(/\bok\b/);
  await expect(page.locator('#locator-result .match-link')).toHaveCount(1);
  await expect(page.locator('#locator-result .match-link')).toContainText('e1');
  await expect(page.locator('#locator-result .match-link')).toContainText('Play');
  await expect(page.locator('#tree .tree-row[data-id="1"].match')).toHaveCount(1);

  await page.locator('#locator-input').fill('role=button[name="Play"]');
  // Let the input debounce settle before the explicit Resolve/Verify calls.
  await page.waitForTimeout(400);
  await page.locator('#resolve').click();
  await expect(page.locator('#locator-result')).toContainText('1 match');
  await page.locator('#verify').click();
  const verified = page.locator('#locator-result');
  await expect(verified).toHaveClass(/\bok\b/);
  for (const text of ['count 1', 'unique', 'visible', 'stable', 'e1']) {
    await expect(verified).toContainText(text);
  }

  await page.locator('#clear-matches').click();
  await expect(page.locator('#locator-result')).toHaveText('');
  await expect(page.locator('#tree .tree-row[data-id="1"].match')).toHaveCount(0);

  // Invalid grammar answers 422: the auto-resolve debounce and an explicit
  // Resolve each count as one expected failure, with the error shown.
  await page.locator('#locator-input').fill('role=');
  await expect(page.locator('#locator-result')).toHaveClass(/error/);
  await expect(page.locator('#locator-result')).toContainText("expected a value after '='");
  await page.locator('#resolve').click();
  await expect(page.locator('#toast')).toContainText("expected a value after '='");
  await expect(page.locator('#toast')).toHaveClass(/error/);
  await expect.poll(() => issues.expectedLocatorFailures).toBe(2);
  await expectNoBrowserErrors(issues);
});

test('the element filter runs a locator and reports invalid grammar', async ({ page }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);

  await page.locator('#tree-filter').fill('role=button[name="Play"]');
  await expect(page.locator('#tree-count')).toHaveText('1 match · 2 nodes');
  await expect(page.locator('#tree .tree-row')).toHaveCount(1);
  await expect(page.locator('#tree .tree-row[data-id="1"].match')).toHaveCount(1);

  await page.locator('#tree-filter').press('Shift+Escape');
  await expect(page.locator('#tree-filter')).toHaveValue('');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expect(page.locator('#tree-count')).toHaveText('2 nodes');

  await page.locator('#tree-filter').fill('role=');
  await expect(page.locator('#tree-count')).toContainText('invalid locator: expected a value after');
  await expect(page.locator('#tree-count')).toHaveClass(/error/);
  await expect.poll(() => issues.expectedLocatorFailures).toBe(1);

  await page.locator('#tree-filter').press('Shift+Escape');
  await expect(page.locator('#tree-filter')).toHaveValue('');
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expectNoBrowserErrors(issues);
});
