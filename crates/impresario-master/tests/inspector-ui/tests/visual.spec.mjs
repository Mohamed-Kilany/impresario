// Visual-regression baselines (RD-9). The committed PNGs are generated on the
// CI `ubuntu-latest` runner with the pinned Playwright Chromium, so the fonts
// and rasterizer match the gate. Local Windows captures are not comparable and
// must not be committed. Animations and reduced motion are disabled for every
// capture, the pointer is parked away from the panels and focus is cleared so
// hover/focus chrome cannot leak into a baseline.

import { test, expect } from '@playwright/test';
import { boot, openScene, selectNode, startMock } from './support.mjs';

// Baseline files are per platform (`*-linux.png`). Only Linux baselines are
// committed; a local Windows run skips unless it explicitly wants to inspect
// its own captures (`IMPRESARIO_VISUAL_LOCAL=1`), which are never committed.
test.skip(
  process.platform !== 'linux' && !process.env.IMPRESARIO_VISUAL_LOCAL,
  'visual baselines are generated on the CI Linux runner',
);

test.use({
  colorScheme: 'light',
  reducedMotion: 'reduce',
  launchOptions: { args: ['--font-render-hinting=none'] },
});

// Same-runner rasterization is exact; the tolerance only absorbs incidental
// anti-aliasing drift after a runner image update.
const SHOT = {
  animations: 'disabled',
  caret: 'hide',
  maxDiffPixelRatio: 0.002,
  threshold: 0.2,
};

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

async function settle(page) {
  await page.evaluate(() => {
    if (document.activeElement && typeof document.activeElement.blur === 'function') {
      document.activeElement.blur();
    }
  });
  await page.mouse.move(0, 0);
  await expect.poll(() => page.evaluate(() => {
    const image = document.getElementById('screenshot');
    return Boolean(image && image.complete && image.naturalWidth > 0);
  })).toBe(true);
}

async function shot(page, name, options = {}) {
  await settle(page);
  await expect(page).toHaveScreenshot(name, { ...SHOT, ...options });
}

test('inspector panels in light and dark themes', async ({ page }) => {
  test.setTimeout(240_000);
  await boot(page, baseUrl);
  await selectNode(page, 1);
  await expect(page.locator('.details dd').first()).toBeVisible();
  await shot(page, 'elements-light.png');

  await page.locator('[data-panel-tab="locators"]').click();
  await expect(page.locator('[data-panel="locators"]')).toHaveClass(/is-active/);
  await shot(page, 'locators-light.png');

  await page.locator('[data-panel-tab="scenes"]').click();
  await openScene(page, 'Smoke.scene');
  await page.evaluate(() => { document.getElementById('scene-table-wrap').open = true; });
  await expect(page.locator('#scene-table table')).toBeVisible();
  await expect(page.locator('#composer-locator-state')).not.toContainText('Checking');
  await shot(page, 'scenes-light.png');

  await page.locator('[data-panel-tab="session"]').click();
  await expect(page.locator('#session-status')).toContainText('Attached');
  await shot(page, 'session-light.png');

  await page.locator('[data-panel-tab="elements"]').click();
  await page.keyboard.press('Control+k');
  await expect(page.locator('#palette')).toBeVisible();
  await shot(page, 'palette-light.png');
  await page.keyboard.press('Escape');
  await page.keyboard.press('?');
  await expect(page.locator('#shortcuts')).toBeVisible();
  await shot(page, 'shortcuts-light.png');
  await page.keyboard.press('Escape');

  // Persisted theme is per browser context, so the dark captures start from
  // the same panel and selection state (the open scene and open table stay).
  await page.locator('#theme-toggle').click();
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.theme)).toBe('dark');
  await shot(page, 'elements-dark.png');

  await page.locator('[data-panel-tab="locators"]').click();
  await shot(page, 'locators-dark.png');
  await page.locator('[data-panel-tab="scenes"]').click();
  await shot(page, 'scenes-dark.png');
  await page.locator('[data-panel-tab="session"]').click();
  await shot(page, 'session-dark.png');

  await page.locator('[data-panel-tab="elements"]').click();
  await page.keyboard.press('Control+k');
  await shot(page, 'palette-dark.png');
  await page.keyboard.press('Escape');
  await page.keyboard.press('?');
  await shot(page, 'shortcuts-dark.png');
});

test('narrow stacked layout', async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 820, height: 1000 });
  await boot(page, baseUrl);
  await selectNode(page, 1);
  await expect(page.locator('.details dd').first()).toBeVisible();
  await page.evaluate(() => {
    window.scrollTo(0, 0);
    // At <=860 the page scrolls on `body`, not the window.
    document.body.scrollTop = 0;
    document.documentElement.scrollTop = 0;
  });
  await shot(page, 'narrow-top-light.png');
  await expect(page.locator('.inspector-panel')).toHaveScreenshot('narrow-inspector-light.png', SHOT);
});
