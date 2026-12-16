// Scene authoring end to end: the dialog-free preview -> commit -> verify ->
// undo flow, including fill/replace/rename/remove, new scenes, missing and
// ambiguous columns, and the "no prompt()/confirm(), no runtime errors" rule.

import { test, expect } from '@playwright/test';
import {
  boot,
  expectNoBrowserErrors,
  mockScene,
  openScene,
  sceneRow,
  selectNode,
  startMock,
  useScenario,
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

test('scene authoring preview, commit, verify and undo flow', async ({ page, request }) => {
  const issues = await watchPage(page);
  await boot(page, baseUrl);
  await page.locator('[data-panel-tab="scenes"]').click();
  await expect(page.locator('#scene-dock')).toBeVisible();

  // The tree only paints while Elements is active; select there and return to
  // Scenes so the composer keeps its live-selection seeding.
  async function selectInElements(id) {
    await page.locator('[data-panel-tab="elements"]').click();
    await selectNode(page, id);
    await page.locator('[data-panel-tab="scenes"]').click();
  }

  await test.step('open a scene with its composer and table', async () => {
    await openScene(page, 'Smoke.scene');
    await expect(page.locator('#composer')).toBeVisible();
    await expect(page.locator('#scene-table-count')).toHaveText('2 pieces');
  });

  await test.step('selection fills the locator, row and column', async () => {
    await selectInElements(1);
    await expect(page.locator('#composer-row')).toHaveValue('Play');
    await expect(page.locator('#composer-locator')).toHaveValue('role=button[name="Play"]');
    await expect(page.locator('.column-chip.is-active')).toHaveText('android');
    expect(await page.locator('#composer-suggestions .composer-suggestion').count())
      .toBeGreaterThanOrEqual(2);
  });

  await test.step('preview -> commit -> verify writes a new row', async () => {
    await page.locator('#composer-preview').click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    await expect(page.locator('#composer-diff')).toContainText('+Play');
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');

    const scene = await mockScene(request, baseUrl, 'Smoke.scene');
    const play = scene.pieces.find((piece) => piece.name === 'Play');
    expect(play, 'Play row exists').toBeTruthy();
    expect(play.selectors.some((selector) => selector.key === 'android' &&
      selector.raw === 'role=button[name="Play"]'), 'Play row committed to the mock scene').toBeTruthy();
    await expect(page.locator('#composer-message')).toContainText('Locator verified');
    await expect(page.locator('#scene-table tbody tr')).toHaveCount(3);
  });

  await test.step('clicking an empty cell fills the selected locator', async () => {
    await selectInElements(2);
    await expect(page.locator('#composer-locator')).toHaveValue('role=textbox[name="Search"]');
    await page.evaluate(() => { document.getElementById('scene-table-wrap').open = true; });
    await sceneRow(page, 'SearchInput').locator('td').nth(2).click();
    await expect(page.locator('#composer-row-state')).toContainText('Fills an empty cell');
    await expect(page.locator('#composer-preview')).toHaveText('Preview fill');
    await page.locator('#composer-preview').click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');

    const scene = await mockScene(request, baseUrl, 'Smoke.scene');
    const searchInput = scene.pieces.find((piece) => piece.name === 'SearchInput');
    expect(searchInput.selectors.some((selector) => selector.key === 'android' &&
      selector.raw === 'role=textbox[name="Search"]'), 'SearchInput cell filled').toBeTruthy();
  });

  await test.step('replacing an occupied cell requires the inline confirmation', async () => {
    await sceneRow(page, 'NowPlaying').locator('td').nth(2).click();
    await expect(page.locator('#composer-locator')).toHaveValue('role=button[name="Now Playing"]');
    await expect(page.locator('#composer-row-state')).toContainText('Replaces');
    await page.locator('#composer-suggestions .composer-suggestion').first().click();
    await expect(page.locator('#composer-locator')).toHaveValue('role=textbox[name="Search"]');
    await page.locator('#composer-preview').click();
    await expect(page.locator('#composer-message')).toContainText('already contains');
    await page.locator('#composer-message').getByRole('button', { name: 'Preview replacement', exact: true }).click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    const replacementDiff = await page.locator('#composer-diff').textContent();
    expect(replacementDiff.includes('-') && replacementDiff.includes('+'),
      'replacement diff shows both sides').toBeTruthy();
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');

    const scene = await mockScene(request, baseUrl, 'Smoke.scene');
    const nowPlaying = scene.pieces.find((piece) => piece.name === 'NowPlaying');
    expect(nowPlaying.selectors.find((selector) => selector.key === 'android').raw,
      'occupied cell replaced after confirmation').toBe('role=textbox[name="Search"]');
  });

  await test.step('row rename uses preview + commit', async () => {
    await sceneRow(page, 'NowPlaying').getByRole('button', { name: 'Rename', exact: true }).click();
    const rename = page.locator('.row-rename');
    await expect(rename).toBeVisible();
    await rename.fill('NowPlayingPrimary');
    await rename.press('Enter');
    await expect(page.locator('#composer-diff')).toBeVisible();
    await expect(page.locator('#composer-diff')).toContainText('NowPlayingPrimary');
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');

    const scene = await mockScene(request, baseUrl, 'Smoke.scene');
    expect(scene.pieces.some((piece) => piece.name === 'NowPlayingPrimary'), 'row renamed').toBeTruthy();
  });

  await test.step('row removal uses preview + commit', async () => {
    await sceneRow(page, 'SearchInput').getByRole('button', { name: 'Remove', exact: true }).click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    await expect(page.locator('#composer-diff')).toContainText('-SearchInput');
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');

    const scene = await mockScene(request, baseUrl, 'Smoke.scene');
    expect(scene.pieces.some((piece) => piece.name === 'SearchInput'), 'row removed').toBeFalsy();
  });

  await test.step('undo restores the previous scene', async () => {
    await page.getByRole('button', { name: 'Undo last inspector edit', exact: true }).click();
    await expect(page.locator('#composer-message')).toContainText('Undid');

    const scene = await mockScene(request, baseUrl, 'Smoke.scene');
    expect(scene.pieces.some((piece) => piece.name === 'SearchInput'), 'undo restored the row').toBeTruthy();
  });

  await test.step('new scene form creates and opens a scene', async () => {
    await page.locator('#scene-new-toggle').click();
    await expect(page.locator('#scene-create')).toBeVisible();
    await page.locator('#scene-new-path').fill('scenes/Created.scene');
    await page.locator('#scene-new-platforms').fill('android');
    await page.locator('#scene-create-confirm').click();
    await expect(page.locator('#scene-meta')).toContainText('scenes/Created.scene');
    await expect(page.locator('#scene-create')).toBeHidden();
    await expect(page.locator('#scene-table-count')).toHaveText('0 pieces');
    await expect(page.locator('.column-chip.is-active')).toHaveText('android');
  });

  await test.step('missing column -> add column -> commit the element', async () => {
    await useScenario(request, baseUrl, 'missing');
    await openScene(page, 'Missing.scene');
    await selectInElements(1);
    await expect(page.locator('#composer-columns')).toContainText('No android column');
    await page.getByRole('button', { name: 'Add android column', exact: true }).click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');
    let scene = await mockScene(request, baseUrl, 'Missing.scene');
    expect(scene.columns.some((column) => column.platform === 'android'), 'android column added').toBeTruthy();

    await expect(page.locator('.column-chip.is-active')).toHaveText('android');
    await expect(page.locator('#composer-preview')).toBeEnabled();
    await page.locator('#composer-preview').click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');
    scene = await mockScene(request, baseUrl, 'Missing.scene');
    expect(scene.pieces.some((piece) => piece.name === 'Play'), 'element added after adding the column').toBeTruthy();
  });

  await test.step('ambiguous column requires an explicit chip', async () => {
    await useScenario(request, baseUrl, 'ambiguous');
    await openScene(page, 'Ambiguous.scene');
    await selectInElements(1);
    await expect(page.locator('#composer-columns')).toContainText('Several android columns');
    await expect(page.locator('.column-chip')).toHaveText(['phone', 'tablet']);
    await expect(page.locator('.column-chip.is-active')).toHaveCount(0);
    await expect(page.locator('#composer-preview')).toBeDisabled();

    await page.locator('.column-chips button', { hasText: 'phone' }).click();
    await expect(page.locator('.column-chip.is-active')).toHaveText('phone');
    await expect(page.locator('#composer-preview')).toBeEnabled();
    await page.locator('#composer-preview').click();
    await expect(page.locator('#composer-diff')).toBeVisible();
    await page.locator('#composer-commit').click();
    await expect(page.locator('#composer-message')).toContainText('Committed');

    const scene = await mockScene(request, baseUrl, 'Ambiguous.scene');
    const play = scene.pieces.find((piece) => piece.name === 'Play');
    expect(play && play.selectors.some((selector) => selector.key === 'android'),
      'explicit column choice resolves the ambiguity').toBeTruthy();
  });

  await test.step('no prompt/confirm dialogs and no runtime errors', async () => {
    const calls = await page.evaluate(() => window.__inspectorDialogs);
    expect(calls.prompts.length + calls.confirms.length, 'scene flow used no prompt() or confirm()').toBe(0);
    expect(issues.expectedConflicts, 'exactly one deliberate 409 from the inline-confirmation preview').toBe(1);
    await expectNoBrowserErrors(issues);
  });
});
