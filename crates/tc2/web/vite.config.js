// Build del panel (TASK-241). Lo lanza solo `cargo xtask web`.
//
// - Las SFC se precompilan con @vitejs/plugin-vue; `vue` se resuelve al runtime
//   sin compilador, asi que no hay `eval` ni `new Function` y la CSP
//   `default-src 'self'` basta.
// - Salida con nombres fijos, sin hash ni sourcemaps, para que `dist/` sea
//   reproducible y el servidor lo embeba con una tabla fija.
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  base: "/",
  define: {
    __VUE_OPTIONS_API__: false,
    __VUE_PROD_DEVTOOLS__: false,
    __VUE_PROD_HYDRATION_MISMATCH_DETAILS__: false,
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    sourcemap: false,
    cssCodeSplit: false,
    modulePreload: false,
    assetsInlineLimit: 0,
    rollupOptions: {
      output: {
        entryFileNames: "app.js",
        chunkFileNames: "app-[name].js",
        assetFileNames: "app.[ext]",
      },
    },
  },
});
