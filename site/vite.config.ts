import path from 'node:path';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';
import project from '../package.json' with { type: 'json' };
import { languagePages } from './pagesPlugin.ts';

const inSite = (file: string) => path.resolve(import.meta.dirname, file);

export default defineConfig({
  root: inSite('.'),
  /** GitHub Pages serves the page under the name of the repository. */
  base: '/wipecheck/',
  appType: 'mpa',
  plugins: [react(), languagePages()],
  define: { APP_VERSION: JSON.stringify(project.version) },
  clearScreen: false,
  server: { host: '127.0.0.1', port: 5191, strictPort: true, fs: { allow: [inSite('..')] } },
  build: {
    outDir: inSite('../dist-site'),
    emptyOutDir: true,
    /** The demo is the whole program with its eight languages, and it loads only when it is needed. */
    chunkSizeWarningLimit: 800,
    rolldownOptions: { input: [inSite('index.html'), inSite('demo/index.html')] },
  },
});
