import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// SharedArrayBuffer needs cross-origin isolation (spec §2.2 snapshot channel).
const isolationHeaders = {
  'Cross-Origin-Opener-Policy': 'same-origin',
  'Cross-Origin-Embedder-Policy': 'require-corp',
};

export default defineConfig({
  root: 'web',
  base: './',
  plugins: [react()],
  // fs.allow: the web root also reads ../data (vehicle.yaml) at build time.
  server: { headers: isolationHeaders, port: 5173, strictPort: true, fs: { allow: ['..'] } },
  preview: { headers: isolationHeaders, port: 4173, strictPort: true },
  worker: { format: 'es' },
  build: {
    outDir: '../dist',
    emptyOutDir: true,
    target: 'es2022',
    rollupOptions: { input: { main: 'web/index.html', bench: 'web/bench.html', engine: 'web/engine.html' } },
  },
});
