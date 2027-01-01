import { calls, connected, emit, expect, LOGIN, open, PULLED_AT, recordedSnapshot, sent, signedOut, test } from "./fixtures.ts"
import { main, nav, PAGES, show, status, title } from "./pages.ts"

test.describe("desktop", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("lists the four pages and marks the current one", async ({ page }) => {
    await connected(page)
    const items = nav(page).getByRole("button")
    await expect(items).toHaveCount(4)
    for (const [index, name] of PAGES.entries()) {
      await items.nth(index).click()
      if (name !== "Network") await expect(title(page)).toHaveText(name)
      await expect(items.nth(index)).toHaveAttribute("aria-current", "page")
      await expect(nav(page).locator("[aria-current]")).toHaveCount(1)
    }
    await expect(nav(page).getByRole("button", { name: "Messages, 1 unread" })).toBeVisible()
  })

  test("opens pages with the keyboard", async ({ page }) => {
    await connected(page)
    const current = nav(page).locator("[aria-current]")
    for (const [index, name] of PAGES.entries()) {
      await page.keyboard.press(`Control+${index + 1}`)
      await expect(current).toHaveAccessibleName(new RegExp(`^${name}`))
    }
    // There is no fifth page.
    await page.keyboard.press("Control+5")
    await expect(current).toHaveAccessibleName(/^Messages/)
    // A character alone does nothing.
    await page.keyboard.press("1")
    await expect(current).toHaveAccessibleName(/^Messages/)
  })

  test("refreshes with F5 and Ctrl+R instead of loading the page again", async ({ page }) => {
    await connected(page, {}, { nextPull: recordedSnapshot() })
    await page.evaluate(() => Object.assign(window, { stillHere: true }))
    await page.keyboard.press("F5")
    await expect(status(page)).toContainText("Connected")
    await page.keyboard.press("Control+r")
    await expect.poll(() => calls(page, "pull")).toBe(2)
    expect(await page.evaluate(() => "stillHere" in window)).toBe(true)
  })

  test("follows the system until the user chooses", async ({ page }) => {
    await connected(page)
    await expect(page.locator("html")).toHaveClass("light")
    await page.emulateMedia({ colorScheme: "dark" })
    await expect(page.locator("html")).toHaveClass("dark")
  })

  test("skips the menu", async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit reaches links with Option+Tab")
    await connected(page)
    await page.keyboard.press("Tab")
    await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused()
    await page.keyboard.press("Enter")
    await expect(main(page)).toBeFocused()
  })
})

test.describe("states", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("starts on the sign-in page without a saved login", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(status(page)).toHaveText("Signed out")
    await expect(nav(page)).toHaveCount(0)
    await expect.poll(() => calls(page, "pull")).toBe(0)
  })

  test("starts on Network with a saved login", async ({ page }) => {
    await open(page, { snapshot: { ...signedOut(), status: "connecting" }, login: LOGIN })
    await expect(main(page).locator("[aria-busy=true]")).toBeVisible()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
    await emit(page, recordedSnapshot())
    await expect(main(page).locator("[aria-busy=true]")).toHaveCount(0)
  })

  test("shows data while the login store waits to be unlocked", async ({ page }) => {
    await open(page, { snapshot: recordedSnapshot(), login: "locked" })
    await expect(nav(page)).toBeVisible()
  })

  test("offers the sign-in page when the login store does not answer", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: "locked" })
    await expect(main(page).locator("[aria-busy=true]")).toBeVisible()
    await page.clock.runFor(2100)
    await expect(title(page)).toHaveText("Connect to your Deco")
  })

  test("asks every 15 seconds and calls data old after 60", async ({ page }) => {
    await connected(page)
    await page.clock.runFor(16_000)
    expect(await sent(page, "pull")).toEqual([{ byUser: false }])
    await expect(status(page)).toContainText("Refreshing")
    // No answer: each refresh is given up after 30 seconds, and the next one starts 15 seconds later.
    await page.clock.runFor(31_000)
    await expect(status(page)).toContainText("Connected")
    await page.clock.runFor(45_000)
    await expect(status(page)).toContainText("Out of date")
    expect(await calls(page, "pull")).toBe(2)
    await page.clock.runFor(15_000)
    expect(await calls(page, "pull")).toBe(3)
  })

  test("ignores Refresh while a refresh runs", async ({ page }) => {
    await connected(page)
    const button = page.getByRole("button", { name: "Refresh data now" })
    await button.click()
    await expect(button).toHaveAttribute("aria-disabled", "true")
    await button.click({ force: true })
    expect(await sent(page, "pull")).toEqual([{ byUser: true }])
  })

  test("announces a refresh by the user, not an automatic one", async ({ page }) => {
    await connected(page, {}, { nextPull: recordedSnapshot({ pulled_at_unix: PULLED_AT + 30 }) })
    const spoken = page.getByRole("banner").getByRole("status")
    await page.clock.runFor(31_000)
    await expect(status(page)).toContainText("18:30:30")
    await expect(spoken).toHaveText("Connected")
    await page.getByRole("button", { name: "Refresh data now" }).click()
    await page.clock.runFor(100)
    await expect(spoken).toHaveText("Updated 18:30:30")
  })

  test("announces a refresh only after the connection it needed", async ({ page }) => {
    await connected(page)
    const spoken = page.getByRole("banner").getByRole("status")
    await page.getByRole("button", { name: "Refresh data now" }).click()
    await emit(page, recordedSnapshot({ status: "connecting" }))
    await expect(spoken).toHaveText("Connecting")
    await emit(page, recordedSnapshot({ pulled_at_unix: PULLED_AT + 4 }))
    await expect(spoken).toHaveText("Updated 18:30:04")
  })
})

test.describe("phone", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true })

  test("has one menu, at the bottom", async ({ page }) => {
    await connected(page)
    await expect(page.getByRole("navigation", { name: "Main" })).toHaveCount(1)
    await expect(nav(page).getByRole("button")).toHaveCount(4)
    const box = await nav(page).boundingBox()
    expect(box!.y + box!.height).toBe(844)
    await show(page, "Messages")
  })

  test("keeps the page when the phone is turned", async ({ page }) => {
    await connected(page)
    await show(page, "Settings")
    await page.setViewportSize({ width: 844, height: 390 })
    await expect(title(page)).toHaveText("Settings")
    const box = await nav(page).boundingBox()
    expect(box!.y + box!.height).toBe(390)
  })
})
