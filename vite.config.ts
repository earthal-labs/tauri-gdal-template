import { defineConfig } from "vite";

export default defineConfig({
  // Keep Rust errors on screen.
  clearScreen: false,
  server: {
    // Tauri expects the page at this address (`devUrl` in tauri.conf.json).
    port: 1420,
    strictPort: true,
    // Tauri rebuilds the Rust side itself.
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
