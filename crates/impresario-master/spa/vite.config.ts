import { defineConfig, type Plugin } from 'vite';

// The inspector server maps these URLs to the embedded constants:
//   /                       -> index.html
//   /assets/app.js          -> app.js
//   /assets/app.css         -> app.css
//   /favicon.svg            -> favicon.svg
// Vite emits flat files into ../src/inspector/assets with base '/', so the
// built script would normally be referenced as /app.js; the post hook points
// it back at the server's fixed /assets/app.js URL.
function inspectorAssetPaths(): Plugin {
  return {
    name: 'inspector-asset-paths',
    transformIndexHtml: {
      order: 'post',
      handler(html) {
        // The stylesheet is a public file copied to app.css and served at the
        // fixed /assets/app.css URL; inject it here so Vite does not warn that
        // the URL is missing at build time.
        return html.replace(
          /\n?[ \t]*<script type="module"([^>]*) src="\/app\.js"><\/script>/,
          '\n<link rel="stylesheet" href="/assets/app.css">\n<script type="module"$1 src="/assets/app.js"></script>',
        );
      },
    },
  };
}

// The built files are committed; the `inspector UI` CI job rebuilds and fails
// if the embedded assets drift.
export default defineConfig({
  base: '/',
  publicDir: 'public',
  appType: 'spa',
  plugins: [inspectorAssetPaths()],
  build: {
    outDir: '../src/inspector/assets',
    emptyOutDir: true,
    target: 'es2022',
    minify: false,
    sourcemap: false,
    modulePreload: false,
    rollupOptions: {
      output: {
        entryFileNames: 'app.js',
        chunkFileNames: '[name].js',
        assetFileNames: '[name][extname]',
      },
    },
  },
});
