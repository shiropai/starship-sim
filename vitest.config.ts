import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    include: ['web/src/**/*.test.ts', 'tests/checkpoints/**/*.test.ts'],
    environment: 'node',
  },
});
