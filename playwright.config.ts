import { defineConfig } from "@playwright/test"

// The same choice as in vite.config.ts. Each layout has its own tests and images.
const testDir = process.env.DECO_LAYOUT === "old" ? "e2e/old" : "e2e"

export default defineConfig({
  testDir,
  testIgnore: process.env.DECO_LAYOUT === "old" ? undefined : "old/**",
  outputDir: "test-results",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  // One set of images, made in the container that CI uses.
  snapshotPathTemplate: "{testDir}/screenshots/{arg}{ext}",
  expect: { toHaveScreenshot: { maxDiffPixelRatio: 0.005, animations: "disabled" } },
  use: {
    baseURL: "http://localhost:4173",
    locale: "en-US",
    timezoneId: "UTC",
    colorScheme: "light",
  },
  webServer: {
    command: "node e2e/serve.ts",
    port: 4173,
    reuseExistingServer: !process.env.CI,
  },
  projects: [
    { name: "chromium", use: { browserName: "chromium" } },
    { name: "webkit", use: { browserName: "webkit" }, testIgnore: ["**/screenshots.spec.ts", ...(testDir === "e2e" ? ["**/old/**"] : [])] },
  ],
})
