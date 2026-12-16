import { defineConfig } from '@playwright/test';

// The suite serves the real embedded SPA from a mock JSON API (mock-server.mjs)
// and never touches a device, the workspace or the Rust build. It is the
// committed regression behind RD-6/INS-R14; the older smoke harness in the
// ignored target/ tree is no longer required.
export default defineConfig({
  testDir: './tests',
  testMatch: '**/*.spec.mjs',
  timeout: 120_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  workers: 1,
  retries: 0,
  reporter: process.env.CI ? [['github'], ['list']] : [['list']],
  use: {
    browserName: 'chromium',
    headless: true,
    viewport: { width: 1600, height: 1000 },
    actionTimeout: 5_000,
  },
});
