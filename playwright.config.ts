import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'tests/checkpoints',
  testMatch: /.*\.e2e\.ts/,
  timeout: 60_000,
  use: { baseURL: 'http://localhost:4173', trace: 'off' },
  webServer: {
    command: 'npx vite preview',
    url: 'http://localhost:4173',
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
