import { resolve } from "path";
import { defineConfig } from "vite";

export default defineConfig({
  // Source files live under src/ (index.html included there), matching the
  // TECH_REQUIREMENTS.md directory layout.
  root: "src",
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    target: "es2021",
    outDir: "../dist",
    emptyOutDir: true,
    sourcemap: false,
    rollupOptions: {
      input: {
        main: resolve(__dirname, "src/index.html"),
        about: resolve(__dirname, "src/about.html"),
      },
    },
  },
});
