import { defineConfig } from "@playwright/test"

// The real server with a simulated router, on loopback. Each test starts its own.
export default defineConfig({
  testDir: process.env.DECO_LAYOUT === "new" ? "e2e" : "e2e/old",
  testMatch: "server.e2e.ts",
  testIgnore: process.env.DECO_LAYOUT === "new" ? "old/**" : undefined,
  outputDir: "test-results",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  expect: { timeout: 10_000 },
  use: { locale: "en-US", timezoneId: "UTC" },
  projects: [
    { name: "chromium", use: { browserName: "chromium" } },
    { name: "webkit", use: { browserName: "webkit" } },
  ],
})
