import { fileURLToPath } from "node:url"
import solid from "@solidjs/vite-plugin"
import tailwindcss from "@tailwindcss/vite"
import { defineConfig } from "vitest/config"

// Set by `tauri ios dev` and `tauri android dev`: the address the phone can reach.
const host = process.env.TAURI_DEV_HOST
// `DECO_LAYOUT=new` builds the new layout while the old one is still the default.
const layout = process.env.DECO_LAYOUT === "new" ? "./src/app.tsx" : "./src/old/app.tsx"

export default defineConfig({
  plugins: [solid(), tailwindcss()],
  resolve: {
    alias: {
      "~layout": fileURLToPath(new URL(layout, import.meta.url)),
      "~": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },
  // Pre-bundled apart, the app and @ui-sdk/solid would each get their own copy of the core.
  optimizeDeps: { exclude: ["@ui-sdk/core"] },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host ?? false,
    watch: { ignored: ["**/src-tauri/**", "**/crates/**"] },
  },
  build: {
    // The oldest engines in docs/platforms.md.
    target: ["chrome111", "safari16.4"],
    // An inlined file would become a data: address, which the policy refuses.
    assetsInlineLimit: 0,
  },
  test: { include: ["src/**/*.test.ts"] },
})
