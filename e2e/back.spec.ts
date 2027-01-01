import type { Page } from "@playwright/test"
import { connected, expect, LOGIN, pressBack, recordedSnapshot, test } from "./fixtures.ts"
import { main, nav, panel, show, title } from "./pages.ts"
import { openWeb } from "./web.ts"

const current = (page: Page) => nav(page).locator("[aria-current]")
const find = (page: Page) => page.getByRole("dialog", { name: "Find anything" })

/** From the deepest place back to Network, one press at a time. Each step ends with what is left. */
async function wayBack(page: Page, back: () => Promise<unknown>): Promise<void> {
  // A question on a page of the menu.
  await show(page, "Settings")
  await main(page).getByRole("switch", { name: /fast roaming/i }).click()
  await expect(page.getByRole("button", { name: "Keep it on" })).toBeVisible()
  await back()
  await expect(page.getByRole("button", { name: "Keep it on" })).toHaveCount(0)
  await expect(title(page)).toHaveText("Settings")

  // A page with Back.
  await main(page).getByRole("button", { name: /^About Deco/ }).click()
  await expect(title(page)).toHaveText("About Deco")
  await back()
  await expect(title(page)).toHaveText("Settings")
  await expect(main(page).getByRole("button", { name: /^About Deco/ })).toBeFocused()

  // A menu over Devices, then a panel.
  await show(page, "Devices")
  await main(page).getByRole("button", { name: /^Type/ }).click()
  await expect(page.getByRole("menu")).toBeVisible()
  await back()
  await expect(page.getByRole("menu")).toHaveCount(0)
  await main(page).getByRole("button", { name: /^Studio Tablet/ }).click()
  await expect(panel(page)).toBeVisible()
  await back()
  await expect(panel(page)).toHaveCount(0)
  await expect(current(page)).toHaveAccessibleName("Devices")

  // Find lies over everything.
  await page.getByRole("button", { name: "Find anything" }).click()
  await expect(find(page)).toBeVisible()
  await back()
  await expect(find(page)).toHaveCount(0)

  await back()
  await expect(current(page)).toHaveAccessibleName("Network")
}

test.describe("on Android", () => {
  test.use({
    viewport: { width: 390, height: 844 },
    hasTouch: true,
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/148.0 Mobile Safari/537.36",
  })

  test("Back closes one thing after the other and leaves from Network", async ({ page }) => {
    await connected(page)
    expect(await pressBack(page)).toBe(false)
    await wayBack(page, () => pressBack(page))
    // Nothing is left to close: the system leaves the app with its own animation.
    await expect.poll(() => pressBack(page)).toBe(false)
  })
})

test.describe("in a narrow browser", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true })

  test("the Back button of the browser does the same", async ({ page }) => {
    await openWeb(page, { snapshot: recordedSnapshot(), login: LOGIN })
    await expect(nav(page)).toBeVisible()
    const before = await page.evaluate(() => history.length)
    await wayBack(page, () => page.evaluate(() => history.back()))
    // Forward leads nowhere.
    await page.evaluate(() => history.forward())
    await expect(current(page)).toHaveAccessibleName("Network")
    await expect(panel(page)).toHaveCount(0)
    expect(before).toBeGreaterThan(0)
  })
})
