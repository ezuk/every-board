import { defineConfig, devices } from '@playwright/test';

// Another one can be given, for checkouts that are tested at the same time.
const PORT = Number(process.env.PORT ?? 4397);

// A Chrome that is already installed, for machines that cannot download Playwright's browsers.
const CHROME = process.env.CHROME;

export default defineConfig({
  testDir: 'e2e',
  globalSetup: './e2e/setup.ts',
  // The Mac is shared, so only two browsers run at a time.
  workers: 2,
  // Generous, because a busy machine takes long to load the engine.
  timeout: 240_000,
  expect: { timeout: 60_000 },
  reporter: [['list']],
  use: { baseURL: `http://127.0.0.1:${PORT}/every/board/` },
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        launchOptions: CHROME ? { executablePath: CHROME } : {},
      },
    },
    { name: 'firefox', use: devices['Desktop Firefox'] },
    { name: 'webkit', use: devices['Desktop Safari'] },
  ],
  webServer: {
    command: `node tools/serve.ts ${PORT}`,
    url: `http://127.0.0.1:${PORT}/every/board/`,
    reuseExistingServer: false,
  },
});
