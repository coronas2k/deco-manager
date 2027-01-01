import type { Page } from "@playwright/test"
import type { UiLogLine } from "../src/bindings/UiLogLine.ts"
import { connected, emit, expect, expectAccessible, open, recordedSnapshot, signedOut, test } from "./fixtures.ts"
import { main, show, sideways, smallTargets, title } from "./pages.ts"

const NOTE = "123161 bytes · 8600 ms (pause 100, answer 2500, 15 more parts 6000)"
/** As the app keeps it: the newest call last. */
const calls = (from: number, to: number): UiLogLine[] =>
  Array.from({ length: to - from }, (_, i) => ({
    when: String(1797704000 + from + i),
    endpoint: `client_list_${from + i} 0x4012`,
    note: NOTE,
    ok: (from + i) % 10 !== 0,
  }))

const box = (page: Page) => main(page).getByRole("region", { name: "Log" })
const lines = (page: Page) => box(page).getByRole("listitem")
const copy = (page: Page) => main(page).getByRole("button", { name: "Copy log" })

async function openPage(page: Page, log: UiLogLine[]): Promise<void> {
  await open(page, { snapshot: { ...signedOut(), log } })
  await main(page).getByRole("button", { name: "Log", exact: true }).click()
  await expect(title(page)).toHaveText("Log")
}

test.describe("the log as a page", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("shows all calls, the newest first, and leads back", async ({ page }) => {
    await openPage(page, calls(0, 100))
    await expect(main(page)).toContainText("What Deco asked your router, newest first. 90 ok, 10 failed.")
    await expect(lines(page)).toHaveCount(100)
    await expect(lines(page).first()).toContainText("client_list_99 0x4012")
    await expect(lines(page).first()).toContainText(NOTE)
    await expect(lines(page).first()).toContainText("18:14:59")
    await expect(lines(page).last()).toContainText("error")
    await expectAccessible(page)
    await main(page).getByRole("button", { name: "Back", exact: true }).click()
    await expect(main(page).getByRole("button", { name: "Log", exact: true })).toBeFocused()
  })

  test("is only as high as its calls, and takes the focus only while it scrolls", async ({ page }) => {
    await openPage(page, calls(1, 3))
    await expect(main(page)).toContainText("newest first. 2 calls.")
    await expect(box(page)).not.toHaveAttribute("tabindex")
    await emit(page, { ...signedOut(), log: calls(1, 60) })
    await expect(box(page)).toHaveAttribute("tabindex", "0")
    await box(page).focus()
    await page.keyboard.press("End")
    await expect.poll(() => box(page).evaluate((it) => it.scrollTop)).toBeGreaterThan(500)
  })

  test("has nothing to copy without calls", async ({ page }) => {
    await openPage(page, [])
    await expect(main(page)).toContainText("No calls recorded yet.")
    await expect(copy(page)).toHaveCount(0)
    await expect(box(page)).toHaveCount(0)
  })

  test("the lines being read do not move when calls arrive", async ({ page }) => {
    await openPage(page, calls(0, 100))
    const place = (name: string) =>
      lines(page).filter({ hasText: name }).evaluate((it) => Math.round(it.getBoundingClientRect().top))
    await box(page).evaluate((it) => it.scrollTo(0, 1003))
    const before = await place("client_list_77 ")
    // The app keeps 100: the oldest ones drop out.
    await emit(page, { ...signedOut(), log: calls(7, 107) })
    await expect(lines(page).first()).toContainText("client_list_106")
    expect(Math.abs((await place("client_list_77 ")) - before)).toBeLessThanOrEqual(1)
    // At the top, the new calls come into view.
    await box(page).evaluate((it) => it.scrollTo(0, 0))
    await emit(page, { ...signedOut(), log: calls(9, 109) })
    await expect(lines(page).first()).toContainText("client_list_108")
    expect(await box(page).evaluate((it) => it.scrollTop)).toBe(0)
  })

  test("copies all calls, and says when it could not", async ({ page }) => {
    await page.addInitScript(() => {
      Object.defineProperty(navigator, "clipboard", {
        value: {
          writeText: async (text: string) => {
            const all = window as unknown as { copied?: string; refuse?: boolean }
            if (all.refuse) throw new Error("no")
            all.copied = text
          },
        },
      })
    })
    await openPage(page, calls(10, 12))
    await copy(page).click()
    await expect(main(page).getByRole("status")).toHaveText("Copied")
    expect(await page.evaluate(() => (window as unknown as { copied: string }).copied)).toBe(
      `18:13:31\tclient_list_11 0x4012\t${NOTE}\tok\n18:13:30\tclient_list_10 0x4012\t${NOTE}\terror`,
    )
    await page.clock.runFor(2100)
    await page.evaluate(() => Object.assign(window, { refuse: true }))
    await copy(page).click()
    await expect(main(page).getByRole("status")).toHaveText("Could not copy")
    await expect(main(page).getByRole("status")).toBeInViewport()
    expect(await page.evaluate(() => String(getSelection()))).toContain("client_list_10")
  })
})

for (const [width, height] of [[320, 568], [360, 640], [390, 844], [844, 390], [768, 1024], [960, 640], [1440, 900]]) {
  test(`the log fits at ${width}x${height}, as a page and in Settings`, async ({ page }) => {
    await page.setViewportSize({ width, height })
    const fits = async () => {
      const [outer, inner] = [(await main(page).boundingBox())!, (await box(page).boundingBox())!]
      expect(inner.height).toBeGreaterThanOrEqual(159)
      // In a very low window the box keeps 160px, and the page scrolls.
      if (height > 400) expect(inner.y + inner.height).toBeLessThanOrEqual(outer.y + outer.height)
      expect(await box(page).evaluate((it) => it.scrollWidth - it.clientWidth)).toBe(0)
      await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
    }
    await openPage(page, [...calls(0, 99), { ...calls(1, 2)[0], endpoint: "W".repeat(90), note: "N".repeat(200) }])
    await fits()
    // Connected, it is the last section of Settings.
    await emit(page, recordedSnapshot({ log: calls(0, 100) }))
    await show(page, "Settings")
    await main(page).locator("section#log").evaluate((it) => it.scrollIntoView({ block: "start" }))
    await fits()
  })
}

test.describe("About Deco", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true })

  const openAbout = async (page: Page) => {
    await show(page, "Settings")
    await main(page).getByRole("button", { name: /^About Deco/ }).click()
    await expect(title(page)).toHaveText("About Deco")
  }

  test("names the settings that this Deco has", async ({ page }) => {
    await connected(page)
    await openAbout(page)
    await expect(main(page)).toContainText(
      "Night mode for the lights, Fast roaming, Beamforming, Client isolation, UPnP, SIP helper",
    )
    await expect(main(page).getByRole("definition").first()).toHaveText(/^\d+\.\d+\.\d+$/)
    await expect(main(page)).toContainText("TMP channel over SSH")
    await expect(main(page)).toContainText("every 30 s, and when you press Refresh. The client list every 2 min.")
    await expect(main(page).getByRole("switch")).toHaveCount(0)
    await expectAccessible(page)
    expect(await smallTargets(page)).toEqual([])
    await emit(page, recordedSnapshot({ mode: "AP" }))
    await expect(main(page)).toContainText("Beamforming")
    await expect(main(page)).not.toContainText("UPnP")
    await main(page).getByRole("button", { name: "Back to Settings" }).click()
    await expect(title(page)).toHaveText("Settings")
  })

  test("says what happens without auto-refresh", async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("deco-auto-refresh", "off"))
    await connected(page)
    await openAbout(page)
    await expect(main(page)).toContainText("When it connects and when you press Refresh.")
  })
})
