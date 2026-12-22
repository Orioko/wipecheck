import path from 'node:path';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';
import project from './package.json' with { type: 'json' };

export default defineConfig({
  root: path.resolve(import.meta.dirname, 'web'),
  plugins: [react()],
  define: { APP_VERSION: JSON.stringify(project.version) },
  clearScreen: false,
  server: { host: '127.0.0.1', port: 5190, strictPort: true, fs: { allow: [import.meta.dirname] } },
  build: { outDir: path.resolve(import.meta.dirname, 'dist'), emptyOutDir: true },
});
