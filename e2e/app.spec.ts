import AxeBuilder from "@axe-core/playwright"
import type { Page } from "@playwright/test"
import { calls, client, connected, expect, LOGIN, open, PULLED_AT, recordedSnapshot, sent, settings, signedOut, test, unit } from "./fixtures.ts"

const SCREENS = [
  "Overview",
  "Clients",
  "Deco units",
  "Wi-Fi",
  "Internet",
  "Local network",
  "Security",
  "Messages",
  "Connection",
  "About",
]

const title = (page: Page) => page.getByRole("heading", { level: 1 })
const nav = (page: Page) => page.getByRole("navigation", { name: "Main" })
const status = (page: Page) => page.getByTestId("connection-status")
const emit = (page: Page, snap: ReturnType<typeof recordedSnapshot>) => page.evaluate((it) => window.__EMIT__(it), snap)
const sidewaysScroll = (page: Page) =>
  page.evaluate(() => {
    const content = document.getElementById("content")!
    return Math.max(content.scrollWidth - content.clientWidth, document.documentElement.scrollWidth - innerWidth)
  })

test.describe("desktop", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("lists the ten screens and marks the current one", async ({ page }) => {
    await connected(page)
    const items = nav(page).getByRole("button")
    await expect(items).toHaveCount(10)
    for (const [index, name] of SCREENS.entries()) {
      await items.nth(index).click()
      await expect(title(page)).toHaveText(name)
      await expect(items.nth(index)).toHaveAttribute("aria-current", "page")
      await expect(nav(page).locator("[aria-current]")).toHaveCount(1)
    }
    await expect(nav(page).getByRole("button", { name: "Messages, 1 unread" })).toBeVisible()
  })

  test("opens screens with the keyboard", async ({ page }) => {
    await connected(page)
    await page.keyboard.press("Control+4")
    await expect(title(page)).toHaveText("Wi-Fi")
    await page.keyboard.press("Control+0")
    await expect(title(page)).toHaveText("About")
    await page.keyboard.press("Control+1")
    await expect(title(page)).toHaveText("Overview")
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

  test("shows the recorded network", async ({ page }) => {
    await connected(page)
    const content = page.getByRole("main")
    await expect(content).toContainText("Internet is online")
    await expect(content).toContainText("Decos 3/3 online · Clients 2/3 online")
    await expect(content).toContainText("28 Mbps")
    await expect(content).toContainText("4.2 Mbps")
    await expect(content).toContainText("Dynamic IP · 203.0.113.42")
    await expect(content).toContainText("14% / 50%")
    await expect(content).toContainText("Down 942 Mbps · Up 419 Mbps")
    await expect(status(page)).toContainText("Updated 18:30:00")
  })

  test("opens a Deco and a client from Overview and moves the focus to the title", async ({ page }) => {
    await connected(page)
    await page.getByRole("button", { name: "Study, online, strong link, connected through Main Hall, 1 client online" }).click()
    await expect(title(page)).toHaveText("Deco units")
    await expect(title(page)).toBeFocused()
    await nav(page).getByRole("button", { name: "Overview" }).click()
    await page.getByRole("button", { name: /Studio Tablet/ }).click()
    await expect(title(page)).toHaveText("Clients")
  })

  test("keeps the order of clients during a refresh", async ({ page }) => {
    const [a, b] = [client({ mac: "02:00:00:00:00:0A", name: "Alpha", down_kbps: 9000 }), client({ mac: "02:00:00:00:00:0B", name: "Beta", down_kbps: 10 })]
    await connected(page, { clients: [a, b] })
    const rows = page.getByRole("button", { name: /Alpha|Beta/ })
    await rows.nth(1).focus()
    await emit(page, recordedSnapshot({ clients: [{ ...a, down_kbps: 0 }, { ...b, down_kbps: 50_000 }] }))
    await expect(rows.nth(1)).toContainText("50 Mbps")
    await expect(rows.nth(0)).toContainText("Alpha")
    await expect(rows.nth(1)).toBeFocused()
  })

  test("draws many Decos as a list", async ({ page }) => {
    const units = [
      unit({ mac: "0", main: true, nickname: "Main" }),
      ...Array.from({ length: 9 }, (_, i) => unit({ mac: `${i + 1}`, parent_mac: `${i >> 1}`, nickname: `Deco ${i + 1}` })),
    ]
    await connected(page, { units })
    const map = page.getByRole("list", { name: "Mesh map" })
    await expect(map.getByRole("button")).toHaveCount(10)
    await expect(map.locator("svg")).toHaveCount(0)
  })

  test("keeps the chosen appearance and follows the system", async ({ page }) => {
    await connected(page)
    const root = page.locator("html")
    await expect(root).toHaveClass("light")
    await page.emulateMedia({ colorScheme: "dark" })
    await expect(root).toHaveClass("dark")
    await page.getByRole("radio", { name: "Light" }).check()
    await expect(root).toHaveClass("light")
    await page.reload()
    await expect(page.getByRole("radio", { name: "Light" })).toBeChecked()
    await expect(root).toHaveClass("light")
  })

  test("skips the navigation", async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit reaches links with Option+Tab")
    await connected(page)
    await page.keyboard.press("Tab")
    await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused()
    await page.keyboard.press("Enter")
    await expect(page.getByRole("main")).toBeFocused()
  })

  test("fits the smallest window without scrolling", async ({ page }) => {
    await page.setViewportSize({ width: 860, height: 600 })
    await connected(page)
    expect(await nav(page).evaluate((it) => it.scrollHeight - it.clientHeight)).toBeLessThanOrEqual(0)
    await expect(page.getByText("Dynamic IP · 203.0.113.42")).toBeInViewport({ ratio: 1 })
  })

  test("shows names in the narrow sidebar as tooltips", async ({ page }) => {
    await page.setViewportSize({ width: 680, height: 700 })
    await connected(page)
    await nav(page).getByRole("button", { name: "Clients" }).hover()
    await expect(page.getByRole("tooltip")).toContainText("Clients")
  })
})

test.describe("connection states", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("starts on Connection without a saved login", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await expect(title(page)).toHaveText("Connection")
    await expect(status(page)).toHaveText("Signed out")
    await expect(page.getByRole("button", { name: "Refresh data now" })).toBeDisabled()
    await nav(page).getByRole("button", { name: "Overview" }).click()
    await expect(page.getByText("Not connected")).toBeVisible()
    await page.getByRole("button", { name: "Go to Connection" }).click()
    await expect(title(page)).toHaveText("Connection")
    await expect.poll(() => calls(page, "pull")).toBe(0)
  })

  test("starts on Overview with a saved login", async ({ page }) => {
    await open(page, { snapshot: { ...signedOut(), status: "connecting" }, login: LOGIN })
    await expect(title(page)).toHaveText("Overview")
    await expect(page.getByRole("main").locator("[aria-busy=true]")).toBeVisible()
    await emit(page, recordedSnapshot())
    await expect(page.getByText("Internet is online")).toBeVisible()
  })

  test("shows data while the login store waits to be unlocked", async ({ page }) => {
    await open(page, { snapshot: recordedSnapshot(), login: "locked" })
    await expect(page.getByText("Internet is online")).toBeVisible()
  })

  test("keeps the data after a failure", async ({ page }) => {
    await connected(page, { status: "failed", error: "The Deco did not answer." })
    const alert = page.getByRole("alert")
    await expect(alert).toContainText("Connection failed")
    await expect(alert).toContainText("The Deco did not answer. Showing data from 18:30:00.")
    await expect(page.getByText("Internet was online at 18:30:00")).toBeVisible()
    await expect(page.getByText("Main Deco, at 18:30:00")).toBeVisible()
    await expect(nav(page).getByRole("button", { name: "Connection, needs attention" })).toBeVisible()
  })

  test("says when nothing was read before a failure", async ({ page }) => {
    await open(page, { snapshot: { ...signedOut(), status: "failed", error: "The Deco did not answer." }, login: LOGIN })
    await expect(page.getByText("No data yet")).toBeVisible()
  })

  test("shows a partial read on every screen", async ({ page }) => {
    await connected(page, { sync_summary: "2 of 48 requests failed" })
    for (const name of ["Overview", "Security", "About"]) {
      await nav(page).getByRole("button", { name }).click()
      await expect(page.getByText("2 of 48 requests failed")).toBeVisible()
    }
  })

  test("refreshes every 15 seconds and calls data old after 60", async ({ page }) => {
    await connected(page)
    await page.clock.runFor(16_000)
    expect(await calls(page, "pull")).toBe(1)
    expect(await sent(page, "pull")).toEqual([{ byUser: false }])
    await expect(status(page)).toContainText("Refreshing")
    // No answer: each refresh is given up after 30 seconds, and the next one starts 15 seconds later.
    await page.clock.runFor(31_000)
    await expect(status(page)).toContainText("Connected")
    await page.clock.runFor(45_000)
    await expect(page.getByText("This data may be out of date")).toBeVisible()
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
    expect(await calls(page, "pull")).toBe(1)
    expect(await sent(page, "pull")).toEqual([{ byUser: true }])
  })

  test("announces a refresh by the user, not an automatic one", async ({ page }) => {
    await connected(page, {}, { nextPull: recordedSnapshot({ pulled_at_unix: PULLED_AT + 15 }) })
    const spoken = page.getByRole("banner").getByRole("status")
    await page.clock.runFor(16_000)
    await expect(status(page)).toContainText("18:30:15")
    await expect(spoken).toHaveText("Connected")
    await page.getByRole("button", { name: "Refresh data now" }).click()
    await page.clock.runFor(100)
    await expect(spoken).toHaveText("Updated 18:30:15")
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

  test("says that a value is not reported", async ({ page }) => {
    await open(page, { snapshot: { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT }, login: LOGIN })
    const content = page.getByRole("main")
    await expect(content).toContainText("Internet status not reported")
    await expect(content).toContainText("Decos not reported · Clients not reported")
    await expect(content.locator("dd").filter({ hasText: /^Not reported$/ })).toHaveCount(5)
    await expect(content.locator("dd").filter({ hasText: "- -" })).toHaveCount(2)
    await expect(content).not.toContainText(/undefined|null|NaN/)
  })

  test("shows text from the router as text", async ({ page }) => {
    const name = '<img src=x onerror="alert(1)">'
    await connected(page, { clients: [client({ name }), client({ mac: "02:00:00:00:00:0C", name: "هاتف المنزل" })] })
    await expect(page.getByText(name)).toBeVisible()
    const arabic = page.getByText("هاتف المنزل")
    await expect(arabic).toHaveCSS("text-align", "left")
    await expect(page.getByRole("main").locator("img")).toHaveCount(0)
  })
})

test.describe("phone", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true })

  test("has a bottom bar with three tabs and no sidebar", async ({ page }) => {
    await connected(page)
    await expect(page.getByRole("navigation")).toHaveCount(1)
    await expect(nav(page).getByRole("button")).toHaveText(["Overview", "Clients", "More"])
    await expect(nav(page).getByRole("button", { name: "More, 1 unread message" })).toBeVisible()
  })

  test("keeps the same margin on both sides", async ({ page }) => {
    await connected(page)
    const main = page.getByRole("main")
    const margins = () =>
      main.evaluate((it) =>
        [...it.children].map((child) => {
          const box = child.getBoundingClientRect()
          return [box.left, innerWidth - box.right]
        }),
      )
    const even = async () => {
      const found = await margins()
      expect(found.length).toBeGreaterThan(0)
      for (const sides of found) expect(sides).toEqual([16, 16])
    }
    await even()
    await nav(page).getByRole("button", { name: /^More/ }).tap()
    await even()
  })

  test("shows the unread count next to the arrow", async ({ page }) => {
    await connected(page)
    await nav(page).getByRole("button", { name: /^More/ }).tap()
    const row = page.getByRole("main").getByRole("button", { name: "Messages, 1 unread" })
    const count = await row.getByText("1", { exact: true }).boundingBox()
    const arrow = await row.locator("svg").last().boundingBox()
    const whole = await row.boundingBox()
    if (!count || !arrow || !whole) throw new Error("The row is not on the screen")
    expect(arrow.x - (count.x + count.width)).toBeCloseTo(12, 0)
    expect(whole.x + whole.width - (arrow.x + arrow.width)).toBeCloseTo(0, 0)
  })

  test("opens a screen from More and comes back to the same row", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 500 })
    await connected(page)
    await nav(page).getByRole("button", { name: /^More/ }).tap()
    const main = page.getByRole("main")
    await expect(main.getByRole("button")).toHaveCount(8)
    const about = main.getByRole("button", { name: "About" })
    await about.scrollIntoViewIfNeeded()
    const scroll = await main.evaluate((it) => it.scrollTop)
    expect(scroll).toBeGreaterThan(0)
    await about.tap()
    await expect(title(page)).toHaveText("About")
    await expect(title(page)).toBeFocused()
    await expect(nav(page).getByRole("button", { name: /^More/ })).toHaveAttribute("aria-current", "page")
    await page.getByRole("button", { name: "Back to More" }).tap()
    await expect(about).toBeFocused()
    expect(await main.evaluate((it) => it.scrollTop)).toBe(scroll)
  })

  test("keeps the screen when the phone is turned", async ({ page }) => {
    await connected(page)
    await nav(page).getByRole("button", { name: /^More/ }).tap()
    await page.getByRole("main").getByRole("button", { name: "Security" }).tap()
    await page.setViewportSize({ width: 844, height: 390 })
    await expect(title(page)).toHaveText("Security")
    await expect(nav(page).getByRole("button")).toHaveCount(3)
    await page.setViewportSize({ width: 1024, height: 768 })
    await expect(title(page)).toHaveText("Security")
    await expect(nav(page).getByRole("button")).toHaveCount(10)
  })
})

test.describe("Android", () => {
  test.use({
    viewport: { width: 412, height: 915 },
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/140.0 Mobile Safari/537.36",
  })

  test("takes over Back only while there is something to go back to", async ({ page }) => {
    await connected(page)
    const listening = () => page.evaluate(() => window.__CALLS__.filter((it) => it.cmd === "plugin:app|register_listener").length)
    const released = () => page.evaluate(() => window.__CALLS__.filter((it) => it.cmd === "plugin:app|remove_listener").length)
    expect(await listening()).toBe(0)
    await nav(page).getByRole("button", { name: /^More/ }).click()
    await expect.poll(listening).toBe(1)
    await nav(page).getByRole("button", { name: "Overview" }).click()
    await expect.poll(released).toBe(1)
  })
})

const DESKTOP = [
  [860, 600],
  [960, 640],
  [1280, 800],
  [1440, 900],
  [1920, 1080],
]
const TOUCH = [
  [320, 568],
  [360, 640],
  [390, 844],
  [412, 915],
  [844, 390],
  [680, 900],
  [768, 1024],
  [1024, 768],
]

for (const [width, height] of [...DESKTOP, ...TOUCH]) {
  const touch = TOUCH.some((size) => size[0] === width && size[1] === height)
  test.describe(`${width}x${height}${touch ? " touch" : ""}`, () => {
    test.use({ viewport: { width, height }, hasTouch: touch })

    test("never scrolls sideways", async ({ page, browserName }) => {
      await connected(page)
      await expect(page.getByRole("list", { name: "Mesh map" })).toBeVisible()
      const phone = width < 600 || height < 480
      await expect(nav(page).getByRole("button")).toHaveCount(phone ? 3 : 10)
      expect(await sidewaysScroll(page)).toBeLessThanOrEqual(0)
      const coarse = await page.evaluate(() => matchMedia("(pointer: coarse)").matches)
      if (browserName === "chromium") expect(coarse).toBe(touch)
      if (!coarse) return
      const small = await page.evaluate(() =>
        [...document.querySelectorAll("button, input, label")]
          .map((it) => ({ name: it.getAttribute("aria-label") ?? it.textContent, box: it.getBoundingClientRect() }))
          .filter(({ box }) => box.width < 47.9 || box.height < 47.9)
          .map(({ name, box }) => `${name}: ${box.width} x ${box.height}`),
      )
      expect(small).toEqual([])
    })
  })
}

for (const appearance of ["light", "dark"]) {
  for (const [width, height] of [
    [960, 640],
    [390, 844],
  ]) {
    test(`has no accessibility errors in ${appearance} at ${width}`, async ({ page }) => {
      await page.setViewportSize({ width, height })
      await connected(page, { status: "failed", error: "The Deco did not answer.", sync_summary: "2 requests failed" }, { appearance })
      const check = async () => {
        const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"]).analyze()
        expect(violations.map((it) => `${it.id}: ${it.nodes.map((node) => node.target).join(", ")}`)).toEqual([])
      }
      await check()
      await nav(page).getByRole("button").last().click()
      await check()
    })
  }
}

/** What the app asks for itself: how to show its lists, how often to read, and how to sign in. */
const OWN_CONTROLS: Record<string, string[]> = {
  Clients: ["Filter clients", "Filter by Deco unit", "Filter by status", "Sort by"],
  Connection: ["On (30 s)", "Off"],
}
/** The changes that rule 1 of CLAUDE.md lists, as far as they are built. */
const CHANGES: Record<string, string[]> = {
  "Deco units": ["Night mode of the unit LEDs"],
  "Wi-Fi": ["Fast Roaming", "Beamforming", "Client Isolation"],
  "Local network": ["UPnP", "SIP ALG"],
}
const SIGN_IN = ["Deco address", "Account email", "Account password", "On (30 s)", "Off"]

test("offers no way to change the router except the listed changes", async ({ page }) => {
  const controls = page.locator("main :is(input, select, textarea, [role=switch], [contenteditable])")
  const expectOnly = async (names: string[]) => {
    await expect(controls).toHaveCount(names.length)
    for (const [index, name] of names.entries()) await expect(controls.nth(index)).toHaveAccessibleName(name)
  }
  // As a router, where every switch is there.
  const router = settings({ upnp: { on: true, refusal: null }, sip_alg: { on: true, refusal: null } })
  await connected(page, {}, { answers: { setting_state: router } })
  for (const name of SCREENS) {
    await nav(page).getByRole("button", { name: new RegExp(`^${name}`) }).click()
    await expect(title(page)).toHaveText(name)
    await expectOnly(OWN_CONTROLS[name] ?? CHANGES[name] ?? [])
  }
  await nav(page).getByRole("button", { name: "Connection" }).click()
  await emit(page, signedOut())
  await expectOnly(SIGN_IN)
})
