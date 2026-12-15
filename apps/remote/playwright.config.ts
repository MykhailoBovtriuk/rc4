import { defineConfig, devices } from '@playwright/test';

const phone = { viewport: { width: 390, height: 844 }, hasTouch: true };

export default defineConfig({
  testDir: 'e2e',
  workers: 1,
  timeout: 60_000,
  reporter: process.env.CI ? 'github' : 'list',
  use: { trace: 'off' },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'], ...phone } },
    { name: 'webkit', use: { ...devices['Desktop Safari'], ...phone } },
  ],
});
