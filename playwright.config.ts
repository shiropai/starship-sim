import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'tests/checkpoints',
  testMatch: /.*\.e2e\.ts/,
  timeout: 60_000,
  // Stored pictures (C41), one per platform because fonts differ.
  snapshotPathTemplate: 'tests/pictures/{arg}-{platform}{ext}',
  use: { baseURL: 'http://localhost:4173', trace: 'off' },
  webServer: {
    command: 'npx vite preview',
    url: 'http://localhost:4173',
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
