import type { Page } from "@playwright/test"
import { calls, connected, expect, expectAccessible, pressBack, recordedSnapshot, settings, test } from "./fixtures.ts"
import { bigHome, main, nav, show, sideways, smallTargets, title } from "./pages.ts"

const dialog = (page: Page) => page.getByRole("dialog", { name: "Find anything" })
const field = (page: Page) => dialog(page).getByRole("combobox")
const hits = (page: Page) => dialog(page).getByRole("option")
const button = (page: Page) => page.getByRole("banner").getByRole("button", { name: "Find anything" })

test.describe("desktop", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("opens from its field and from Ctrl+F, holds the focus and returns it", async ({ page }) => {
    await connected(page)
    await button(page).click()
    await expect(field(page)).toBeFocused()
    await expect(hits(page)).toHaveText([/^DNS/, /^Address/, /^5 GHz channel48, 160 MHz$/, /^Firmware/])
    await expectAccessible(page)
    for (let i = 0; i < 4; i++) {
      await page.keyboard.press("Tab")
      expect(await dialog(page).evaluate((it) => it.contains(document.activeElement))).toBe(true)
    }
    await page.keyboard.press("Escape")
    await expect(dialog(page)).toBeHidden()
    await expect(button(page)).toBeFocused()

    const item = nav(page).getByRole("button", { name: "Devices" })
    await item.focus()
    await page.keyboard.press("Control+f")
    await expect(field(page)).toBeFocused()
    await page.keyboard.type("wire")
    // One Escape closes, whatever was typed.
    await page.keyboard.press("Escape")
    await expect(dialog(page)).toBeHidden()
    await expect(item).toBeFocused()
  })

  test("Escape leaves the panel behind it open", async ({ page }) => {
    await connected(page)
    const device = main(page).locator(".device").first()
    await device.click()
    await expect(device).toHaveAttribute("aria-pressed", "true")
    await page.keyboard.press("Control+f")
    await page.keyboard.press("Escape")
    await expect(dialog(page)).toBeHidden()
    await expect(device).toHaveAttribute("aria-pressed", "true")
  })

  test("opens a setting at its row, by keyboard alone", async ({ page }) => {
    await connected(page)
    await page.keyboard.press("Control+f")
    await page.keyboard.type("SYSTEM time")
    await expect(hits(page)).toHaveText(["System timeAsia/Bahrain · UTC+03:00"])
    await expect(hits(page).first()).toHaveAttribute("aria-selected", "true")
    await page.keyboard.press("Enter")
    await expect(dialog(page)).toBeHidden()
    await expect(title(page)).toHaveText("Settings")
    await expect(main(page).locator("[data-row=time]")).toBeInViewport({ ratio: 1 })
    await expect(main(page).getByRole("heading", { name: "Decos" })).toBeFocused()
    await expect(page.getByRole("navigation", { name: "Sections" }).locator("[aria-current]")).toHaveText("Decos")
  })

  test("moves with Up and Down", async ({ page }) => {
    await connected(page)
    await page.keyboard.press("Control+f")
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("ArrowUp")
    await expect(hits(page).nth(1)).toHaveAttribute("aria-selected", "true")
    await page.keyboard.press("Enter")
    await expect(main(page).locator("[data-row=wan]")).toBeInViewport({ ratio: 1 })
  })

  test("opens a list for its entry, and Back leads to its row", async ({ page }) => {
    await connected(page)
    await page.keyboard.press("Control+f")
    await page.keyboard.type("wireguard")
    await expect(hits(page)).toHaveText(["WireGuardPort forwarding", "Port forwarding1, WireGuard"])
    await page.keyboard.press("Enter")
    await expect(title(page)).toHaveText("Port forwarding")
    await expect(title(page)).toBeFocused()
    await page.getByRole("button", { name: "Back to Settings" }).click()
    await expect(main(page).locator("[data-row=ports]")).toBeFocused()
    await expect(main(page).locator("[data-row=ports]")).toBeInViewport({ ratio: 1 })
  })

  test("opens a device and a Deco on Network", async ({ page }) => {
    await connected(page)
    for (const query of ["studio tablet", "main hall"]) {
      await show(page, "Messages")
      await page.keyboard.press("Control+f")
      await page.keyboard.type(query)
      await hits(page).first().click()
      await expect(dialog(page)).toBeHidden()
      await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
    }
  })

  test("shows seven hits, says how many more there are, and announces the number", async ({ page }) => {
    await connected(page, bigHome(3, 19))
    await page.keyboard.press("Control+f")
    await page.keyboard.type("device ")
    await expect(hits(page)).toHaveCount(7)
    await expect(dialog(page)).toContainText("and 13 more, keep typing")
    const spoken = page.getByText("20 results", { exact: true })
    await expect(spoken).toHaveCount(0)
    await page.clock.runFor(600)
    await expect(spoken).toHaveCount(1)
    await page.keyboard.type("19")
    await expect(hits(page)).toHaveCount(1)
    await page.clock.runFor(600)
    await expect(page.getByText("1 result", { exact: true })).toHaveCount(1)
    await expect(dialog(page)).not.toContainText("keep typing")
  })

  test("says when nothing matches, and keeps nothing that was typed", async ({ page }) => {
    await connected(page)
    const before = await calls(page, "pull")
    await button(page).click()
    await page.keyboard.type("no such thing")
    await expect(dialog(page)).toContainText("Nothing in the last reading matches.")
    await expect(hits(page)).toHaveCount(0)
    await expectAccessible(page)
    await dialog(page).getByRole("button", { name: "Close" }).click()
    await expect(dialog(page)).toBeHidden()
    expect(await page.evaluate(() => JSON.stringify({ ...localStorage, ...sessionStorage }))).not.toContain("no such")
    await button(page).click()
    await expect(field(page)).toHaveValue("")
    await expect(hits(page)).toHaveCount(4)
    expect(await calls(page, "pull")).toBe(before)
  })

  test("finds the row that an access point keeps for a change", async ({ page }) => {
    const change = { setting: "upnp", on: false, since_ms: 7, stage: "unclear", text: "Not clear.", before: "", wanted: "" } as const
    await connected(page, { mode: "AP" }, { answers: { setting_state: settings({ upnp: { on: null } }, change) } })
    await page.keyboard.press("Control+f")
    await page.keyboard.type("upnp")
    await expect(hits(page).first()).toHaveText("UPnPOn")
  })
})

test.describe("phone", () => {
  for (const [width, height] of [
    [320, 568],
    [390, 844],
    [844, 390],
  ]) {
    test.describe(`${width}x${height}`, () => {
      test.use({ viewport: { width, height }, hasTouch: true })

      test("fits, and can be used with a finger", async ({ page }) => {
        const long = { ...recordedSnapshot().clients[0], mac: "L", name: "A name of sixty-four characters that goes on and on until the end" }
        const home = bigHome(3, 19)
        await connected(page, { ...home, clients: [long, ...home.clients] })
        await button(page).tap()
        await field(page).fill("192.168.69")
        await expect(hits(page)).toHaveCount(7)
        const box = (await dialog(page).boundingBox())!
        expect(box.x).toBeGreaterThanOrEqual(16)
        expect(box.x + box.width).toBeLessThanOrEqual(width - 16)
        expect(box.y + box.height).toBeLessThanOrEqual(height)
        expect(await smallTargets(page)).toEqual([])
        await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
        expect(await field(page).evaluate((it) => getComputedStyle(it).fontSize)).toBe("16px")
        await field(page).fill("sixty-four")
        await expect(hits(page)).toHaveCount(1)
        expect(await dialog(page).evaluate((it) => it.scrollWidth - it.clientWidth)).toBe(0)
      })
    })
  }

  test.describe("Back", () => {
    test.use({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      userAgent: "Mozilla/5.0 (Linux; Android 16) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36",
    })

    test("closes Find first", async ({ page }) => {
      await connected(page)
      await show(page, "Settings")
      await button(page).tap()
      await expect(field(page)).toBeVisible()
      expect(await pressBack(page)).toBe(true)
      await expect(dialog(page)).toBeHidden()
      await expect(title(page)).toHaveText("Settings")
    })
  })
})
