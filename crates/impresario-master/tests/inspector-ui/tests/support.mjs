// Shared harness for the committed inspector UI suite.

import { expect } from '@playwright/test';
import { createMockInspector } from '../mock-server.mjs';

export async function startMock() {
  const mock = createMockInspector();
  await new Promise((resolve) => mock.server.listen(0, '127.0.0.1', resolve));
  const baseUrl = `http://127.0.0.1:${mock.server.address().port}/`;
  return {
    mock,
    baseUrl,
    close: () => new Promise((resolve) => mock.server.close(resolve)),
  };
}

// Replaces prompt()/confirm() and records browser-side failures before any SPA
// script runs, so an accidental dialog or uncaught error fails the test.
// Deliberate HTTP error responses stay counted in the matching expected field
// and must be asserted explicitly by the test that triggers them.
export async function watchPage(page) {
  const issues = {
    dialogs: [],
    pageErrors: [],
    consoleErrors: [],
    expectedConflicts: 0,
    expectedAppSwitchConflicts: 0,
    expectedAttachFailures: 0,
    expectedLocatorFailures: 0,
    expectedNoSnapshot: 0,
  };
  page.on('pageerror', (error) => issues.pageErrors.push(String(error)));
  page.on('console', (message) => {
    if (message.type() !== 'error') return;
    const text = message.text();
    const location = message.location() || {};
    const url = String(location.url || '');
    // Replacing an occupied cell intentionally answers 409 so the SPA can ask
    // for inline confirmation; Chrome logs that response as a console error.
    if (text.includes('409 (Conflict)') && url.includes('/api/scenes/preview')) {
      issues.expectedConflicts += 1;
      return;
    }
    // Native TV transports answer APP_SWITCH_REQUIRES_ATTACH (409) so the SPA
    // can follow up with /api/attach.
    if (text.includes('409 (Conflict)') && url.includes('/api/app')) {
      issues.expectedAppSwitchConflicts += 1;
      return;
    }
    // A deliberate failed attach (device/SDB error) is answered 503.
    if (text.includes('503 (Service Unavailable)') && url.includes('/api/attach')) {
      issues.expectedAttachFailures += 1;
      return;
    }
    // Invalid locator checks answer 422 LOCATOR_INVALID.
    if (text.includes('422') &&
        (url.includes('/api/locator/resolve') || url.includes('/api/locator/verify'))) {
      issues.expectedLocatorFailures += 1;
      return;
    }
    // Booting with no attachment asks for a snapshot and truthfully gets 404
    // NO_SNAPSHOT; the SPA renders the empty state from that answer.
    if (text.includes('404 (Not Found)') && url.includes('/api/snapshot')) {
      issues.expectedNoSnapshot += 1;
      return;
    }
    issues.consoleErrors.push(text);
  });
  page.on('dialog', (dialog) => {
    issues.dialogs.push(dialog.message());
    void dialog.dismiss().catch(() => {});
  });
  await page.addInitScript(() => {
    window.__inspectorDialogs = { prompts: [], confirms: [] };
    window.prompt = function prompt(...args) {
      window.__inspectorDialogs.prompts.push(args);
      return null;
    };
    window.confirm = function confirm(...args) {
      window.__inspectorDialogs.confirms.push(args);
      return false;
    };
  });
  return issues;
}

export async function boot(page, baseUrl) {
  await page.goto(baseUrl);
  await expect(page.locator('#palette-open')).toBeVisible();
  await expect(page.locator('#tree .tree-row')).toHaveCount(2);
  await expect(page.locator('#scene-list option')).toHaveCount(1);
}

export async function expectNoBrowserErrors(issues) {
  expect(issues.dialogs, 'no browser dialogs (prompt/confirm/alert)').toEqual([]);
  expect(issues.pageErrors, 'no page errors').toEqual([]);
  expect(issues.consoleErrors, 'no console errors').toEqual([]);
}

export async function useScenario(request, baseUrl, name) {
  const response = await request.post(baseUrl + '__test/scenario', { data: { name } });
  expect(response.ok(), 'mock scenario ' + name).toBeTruthy();
}

export async function mockState(request, baseUrl) {
  const response = await request.get(baseUrl + '__test/state');
  expect(response.ok()).toBeTruthy();
  return response.json();
}

export async function mockScene(request, baseUrl, scenePath) {
  const state = await mockState(request, baseUrl);
  const scene = state.scenes.find((candidate) => candidate.path === scenePath);
  expect(scene, 'mock scene ' + scenePath).toBeTruthy();
  return scene;
}

export async function openScene(page, name) {
  await page.locator('#scene-search').fill(name);
  await page.locator('#scene-open').click();
  await expect(page.locator('#scene-meta')).toContainText(name);
}

export async function selectNode(page, id) {
  await page.locator(`#tree .tree-row[data-id="${id}"]`).click();
  await expect(page.locator('#tree .tree-row.selected')).toHaveAttribute('data-id', String(id));
}

export function escapeRegExp(value) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

export function sceneRow(page, name) {
  return page.locator('#scene-table tbody tr').filter({
    has: page.locator('td:first-child', { hasText: new RegExp('^' + escapeRegExp(name) + '$') }),
  });
}
