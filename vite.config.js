import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { i18n } from './i18n-plugin.js';
import { news } from './news-plugin.js';
export default defineConfig({
  plugins: [news(), svelte({ preprocess: [i18n()] })],
  build: { target: 'es2022' },
  clearScreen: false,
  server: { port: 1427, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
});
