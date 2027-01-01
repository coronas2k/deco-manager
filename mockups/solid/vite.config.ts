import { fileURLToPath } from "node:url"
import solid from "@solidjs/vite-plugin"
import tailwindcss from "@tailwindcss/vite"
import { defineConfig } from "vite"

export default defineConfig({
  plugins: [solid(), tailwindcss()],
  resolve: { alias: { "~": fileURLToPath(new URL("./src", import.meta.url)) } },
  // One script, so that single-file.mjs can put everything into one page.
  build: { target: ["chrome111", "safari16.4"], rolldownOptions: { output: { codeSplitting: false } } },
})
