import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// Tauri loads the built files from ../ui/dist. The dev server port must match
// build.devUrl in src-tauri/tauri.conf.json.
//
// `--mode gallery` builds only the glass kit gallery (gallery.html) into
// dist-gallery, for the visual tests. It never ships in the app.
export default defineConfig(({ mode }) => ({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build:
    mode === 'gallery'
      ? { target: 'es2022', outDir: 'dist-gallery', emptyOutDir: true, rollupOptions: { input: 'gallery.html' } }
      : { target: 'es2022', outDir: 'dist', emptyOutDir: true },
}));
