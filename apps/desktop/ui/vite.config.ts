import { defineConfig } from "vite";

export default defineConfig({
  base: "/",
  plugins: [{
    name: "embedded-classic-script",
    transformIndexHtml: {
      order: "post",
      handler(html) {
        // The embedded webview uses a custom URI scheme and a single self-contained script.
        const embedded = html.replace('type="module" crossorigin src="/app.js"', 'defer src="/app.js"');
        if (embedded === html) throw new Error("The desktop bundle must contain one embedded script");
        return embedded.replace('rel="stylesheet" crossorigin', 'rel="stylesheet"');
      },
    },
  }],
  build: {
    target: "es2022",
    assetsInlineLimit: 0,
    cssCodeSplit: false,
    modulePreload: false,
    rollupOptions: {
      output: {
        format: "iife",
        entryFileNames: "app.js",
        assetFileNames: "app[extname]",
      },
    },
  },
});
