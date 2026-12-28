/** Browser tests of the all-games test itself, against `web/dist-test`. See `web/README.md`. */
import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: 'e2e-test',
  outputDir: 'test-results',
  workers: 1,
  timeout: 600_000,
  expect: { timeout: 120_000 },
  reporter: [['list']],
  use: { viewport: { width: 390, height: 844 } },
  projects: [
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'], viewport: { width: 390, height: 844 } },
    },
    {
      name: 'firefox',
      use: { ...devices['Desktop Firefox'], viewport: { width: 390, height: 844 } },
    },
    {
      name: 'webkit',
      use: { ...devices['Desktop Safari'], viewport: { width: 390, height: 844 } },
    },
  ],
});
