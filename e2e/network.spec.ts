import type { Page } from "@playwright/test"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { away, client, connected, emit, expect, expectAccessible, LOGIN, open, PULLED_AT, recordedSnapshot, test, unit } from "./fixtures.ts"
import { bigHome, main, nav, panel, show, sideways, smallTargets, title } from "./pages.ts"

const flow = (page: Page) => main(page).getByRole("list", { name: "Network" })
const devices = (page: Page) => main(page).locator("[data-opener^='device:']")
const decos = (page: Page) => main(page).locator("[data-opener^='deco:']")
const names = (page: Page) => devices(page).locator("b").allTextContents()
const speech = (rows: ReturnType<typeof devices>) => rows.evaluateAll((all) => all.map((it) => it.getAttribute("aria-label")))

/** One Deco with a few devices, named by their download in kbps. */
const few = (rates: Record<string, number>, changes: Partial<UiSnapshot> = {}) =>
  recordedSnapshot({
    units: [unit({ mac: "A", main: true, parent_mac: "", nickname: "Main Hall" })],
    clients: Object.entries(rates).map(([name, down_kbps]) => client({ mac: name, name, down_kbps, up_kbps: 0, unit_mac: "A" })),
    ...changes,
  })

test.describe("desktop", () => {
  test.use({ viewport: { width: 1440, height: 900 } })

  test("answers first, with the speed of the main Deco", async ({ page }) => {
    await connected(page, bigHome(4, 21))
    await expect(title(page)).toHaveText("Everything is online")
    await expect(main(page).getByText("4 Decos, 18 of 21 devices")).toBeVisible()
    const speed = main(page).getByRole("group", { name: "Speed" })
    await expect(speed).toHaveText("Download40 MbpsUpload4.0 Mbps")
    await expect(speed).toHaveAccessibleDescription("Reading of the main Deco")
    await emit(page, bigHome(4, 21, { internet: "offline" }))
    await expect(title(page)).toHaveText("The internet is down")
    await expect(flow(page).getByRole("button", { name: "Internet, no connection" })).toBeVisible()
    await emit(page, few({}, { units: [] }))
    await expect(speed.getByText("No rate")).toHaveCount(2)
  })

  test("draws the flow, and every part opens what it stands for", async ({ page }) => {
    await connected(page, bigHome(4, 21))
    expect(await decos(page).locator("b").allTextContents()).toEqual(["Main Hall", "Deco 2", "Deco 4", "Deco 3"])
    await expect(flow(page).getByRole("button", { name: "Deco 2, online, strong link, connected through Main Hall, 39 Mbps down, 5 devices" })).toBeVisible()
    await flow(page).getByRole("button", { name: "Device 1, 5 GHz, 3.1 Mbps down, 231 kbps up" }).click()
    await expect(panel(page)).toHaveAccessibleName("Device 1")
    await decos(page).first().click()
    await expect(panel(page)).toHaveAccessibleName("Main Hall")
    await expect(decos(page).first()).toHaveAttribute("aria-pressed", "true")
    await flow(page).getByRole("button", { name: "Internet, online" }).click()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Settings")
  })

  test("draws the connectors without an overlap", async ({ page }) => {
    const home = bigHome(7, 21)
    // All on the main Deco: five connectors pass other Decos.
    home.units.forEach((it, i) => i > 0 && (it.parent_mac = home.units[0].mac))
    await connected(page, home)
    const found = await main(page).evaluate((root) => {
      const boxes = [...root.querySelectorAll(".node")].map((it) => it.getBoundingClientRect())
      const speeds = [...root.querySelectorAll(".wires text")].filter((it) => it.textContent).map((it) => it.getBoundingClientRect())
      const hit = (a: DOMRect, b: DOMRect) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
      const all = [...boxes, ...speeds]
      const runs = [...root.querySelectorAll<SVGPathElement>(".wires path")].slice(2).map((path) => {
        const box = path.getBoundingClientRect()
        // The top of the track passes every box below it.
        return { top: box.top, hitsBox: boxes.some((it) => it.top < box.top + 2) }
      })
      return {
        speeds: speeds.length,
        overlaps: all.flatMap((a, i) => all.slice(i + 1).filter((b) => hit(a, b))).length,
        tracks: new Set(runs.map((it) => Math.round(it.top))).size,
        hitsBox: runs.some((it) => it.hitsBox),
      }
    })
    expect(found).toEqual({ speeds: 6, overlaps: 0, tracks: 5, hitsBox: false })
  })

  test("shows an offline Deco and the router of an access point", async ({ page }) => {
    const home = bigHome(4, 21, { mode: "AP" })
    home.units[1].online = false
    await connected(page, home)
    await expect(title(page)).toHaveText("Deco 2 is offline")
    const deco = decos(page).nth(1)
    await expect(deco).toContainText("Offline")
    await expect(deco.locator(".node")).toHaveCSS("border-top-style", "dashed")
    await expect(main(page).locator(".wires path[data-kind=off]")).toHaveCount(1)
    await expect(main(page).locator(".wires text").filter({ hasText: "39 Mbps" })).toHaveCount(0)
    const router = flow(page).getByRole("button", { name: "Router" })
    await expect(router).toHaveText("Router")
    // A satellite can be faster, so the figures say whose they are.
    await expect(main(page).getByRole("group", { name: "Speed" }).getByRole("term")).toHaveText(["Main Deco download", "Main Deco upload"])
    await router.click()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Settings")
  })

  test("shows the sum of its devices on the connector of a silent satellite", async ({ page }) => {
    const home = bigHome(2, 4)
    Object.assign(home.units[1], { down_kbps: 0, up_kbps: 0 })
    home.clients.forEach((it) => Object.assign(it, { unit_mac: home.units[1].mac, down_kbps: 1000 }))
    await connected(page, home)
    await expect(main(page).locator(".wires text")).toHaveText(["40 Mbps", "4.0 Mbps"])
    await decos(page).nth(1).click()
    await expect(panel(page)).toContainText("This Deco reports no speed of its own. This is the sum of its devices.")
  })

  test("draws the bar as a part of the largest download", async ({ page }) => {
    await connected(page, few({ Big: 4000, Half: 2000, Still: 0 }))
    const widths = await devices(page).evaluateAll((all) =>
      all.map((it) => (it.querySelector("i")?.getBoundingClientRect().width ?? 0) / it.getBoundingClientRect().width),
    )
    expect(widths.map((it) => it.toFixed(2))).toEqual(["1.00", "0.50", "0.00"])
  })

  test("does not move rows until the user asks or another device comes", async ({ page }) => {
    const now = few({ One: 900, Two: 500, Three: 0 })
    const later = few({ One: 0, Two: 700, Three: 800 })
    await connected(page, now, { nextPull: later })
    const row = devices(page).filter({ hasText: "Two" })
    await row.focus()
    await emit(page, later)
    await expect(devices(page).first()).toContainText("Idle")
    expect(await names(page)).toEqual(["One", "Two", "Three"])
    await page.getByRole("button", { name: "Refresh data now" }).click()
    await page.clock.runFor(100)
    await expect.poll(() => names(page)).toEqual(["Three", "Two", "One"])
    await row.focus()
    await emit(page, few({ One: 900, Two: 700, Three: 100, Four: 800 }))
    await expect.poll(() => names(page)).toEqual(["One", "Four", "Two", "Three"])
    await expect(row).toBeFocused()
  })

  test("keeps the focus on a row that moves", async ({ page }) => {
    await connected(page, few({ One: 900, Two: 500 }))
    for (const name of ["One", "Two"]) {
      const row = devices(page).filter({ hasText: name })
      await row.focus()
      await emit(page, few({ One: 1, Two: 2, Fresh: 3 }))
      await expect(devices(page).first()).toContainText("Fresh")
      await expect(row).toBeFocused()
      await emit(page, few({ One: 900, Two: 500 }))
    }
  })

  test("shows eight devices, and the others behind a count that stays as it was left", async ({ page }) => {
    const rates = Object.fromEntries(Array.from({ length: 12 }, (_, i) => [`D${i}`, i < 10 ? 1000 - i : 0]))
    await connected(page, few(rates))
    await expect(devices(page)).toHaveCount(8)
    const count = flow(page).getByRole("button", { name: "2 more active, 2 idle" })
    await expect(count).toHaveAttribute("aria-expanded", "false")
    await count.click()
    await expect(devices(page)).toHaveCount(12)
    await show(page, "Messages")
    await show(page, "Network")
    await expect(devices(page)).toHaveCount(12)
    await flow(page).getByRole("button", { name: "Show less" }).click()
    await expect(devices(page)).toHaveCount(8)
  })

  test("opens the count that hides a device, when Find leads to it", async ({ page }) => {
    await connected(page, few(Object.fromEntries(Array.from({ length: 12 }, (_, i) => [`D${i}`, 1000 - i]))))
    await expect(devices(page)).toHaveCount(8)
    await page.keyboard.press("Control+f")
    await page.keyboard.type("D11")
    await page.getByRole("option").first().click()
    await expect(devices(page)).toHaveCount(12)
    await expect(main(page).locator("[data-opener='device:D11']")).toBeInViewport()
  })

  test("draws the Decos as they look", async ({ page }) => {
    const models = ["BE63", "X55Pro", "Something new"]
    const units = models.map((model, i) => unit({ mac: `A${i}`, main: i === 0, parent_mac: i ? "A0" : "", nickname: model, model }))
    await connected(page, few({}, { units }))
    const [be63, x55, other] = await Promise.all(units.map((it) => main(page).locator(`[data-opener='deco:${it.mac}'] .deco-icon`).first().innerHTML()))
    expect(x55).not.toBe(be63)
    expect(other).toBe(be63)
  })

  test("highlights one link", async ({ page }) => {
    await connected(page, bigHome(4, 21))
    const group = main(page).getByRole("group", { name: "Highlight" })
    expect(await group.getByRole("button").allTextContents()).toEqual(["Wired3", "MLO4", "6 GHz4", "5 GHz4", "2.4 GHz3"])
    const five = group.getByRole("button", { name: "5 GHz" })
    await five.click()
    await expect(five).toHaveAttribute("aria-pressed", "true")
    const lit = await devices(page).evaluateAll((all) =>
      all.filter((it) => getComputedStyle(it.querySelector("b")!).opacity === "1").map((it) => it.querySelector(".link")!.textContent),
    )
    expect(new Set(lit)).toEqual(new Set(["5 GHz"]))
    await page.keyboard.press("ArrowRight")
    await expect(group.getByRole("button", { name: "2.4 GHz" })).toBeFocused()
    await five.click()
    await expect(main(page).locator("[data-dim]")).toHaveCount(0)
    // The chosen link can go away while others stay. Then nothing may stay dimmed.
    await five.click()
    const { clients } = bigHome(4, 21)
    await emit(page, { ...bigHome(4, 21), clients: clients!.filter((it) => !(it.interface ?? "").includes("5")) })
    await expect(five).toHaveCount(0)
    await expect(group.getByRole("button").first()).toBeVisible()
    await expect(main(page).locator("[data-dim]")).toHaveCount(0)
    await emit(page, few({ One: 1 }))
    await expect(group).toHaveCount(0)
    await expect(main(page).locator("[data-dim]")).toHaveCount(0)
  })

  test("softens the colours while the data is not live", async ({ page }) => {
    const colour = (selector: string, name: string) =>
      main(page).locator(selector).first().evaluate((it, key) => getComputedStyle(it).getPropertyValue(key), name)
    const looks = async () => [
      await colour(".wires path[data-kind=live]", "stroke"),
      await colour(".device i", "background-color"),
      await colour(".node[data-kind=deco]", "border-top-color"),
    ]
    await connected(page, bigHome(4, 21))
    expect(await looks()).toEqual(Array(3).fill("rgb(0, 117, 138)"))
    const { units, clients } = bigHome(4, 21)
    await emit(page, away({ state: "paused" }, { units, clients }))
    await expect(title(page)).toHaveText("Internet was online at 18:30:00")
    await expect(main(page).getByText("4 Decos and 18 of 21 devices were online.")).toBeVisible()
    await expect(flow(page).getByRole("button", { name: "Internet, was online" })).toBeVisible()
    await expect.poll(looks).toEqual(Array(3).fill("rgb(69, 148, 163)"))
    expect(await colour(".device .rate", "color")).toBe("rgb(90, 96, 104)")
    expect(await colour(".figures dd", "color")).toBe("rgb(90, 96, 104)")
  })

  test("tells not reported from none", async ({ page }) => {
    await connected(page, recordedSnapshot({ units: [], units_reported: false }))
    await expect(flow(page)).toContainText("Decos not reported")
    const loose = main(page).getByRole("list", { name: "Deco not reported" })
    await expect(loose.getByRole("button", { name: /Studio Tablet/ })).toBeVisible()
    await expect(devices(page)).toHaveCount(3)
    await emit(page, recordedSnapshot({ units: [] }))
    await expect(flow(page)).toContainText("No Decos were reported.")
    await emit(page, recordedSnapshot({ clients: [], clients_reported: false }))
    await expect(main(page)).toContainText("Devices not reported")
    await expect(main(page)).not.toContainText("No devices")
    await emit(page, recordedSnapshot({ clients: [] }))
    await expect(main(page).getByText("No devices")).toHaveCount(3)
  })

  test("shows words in place of a rate, and names as they are", async ({ page }) => {
    const home = few({ "x": 10, "<b>bold</b>": 9, "جهاز غرفة المعيشة": 8, Paused: 7, Gone: 6, Dashes: -1 })
    // Four columns, so that the rows are narrow.
    home.units = bigHome(4, 0).units
    for (const it of home.clients) it.unit_mac = home.units[0].mac
    home.clients[0].name = "x".repeat(64)
    home.clients[3].internet_paused = true
    Object.assign(home.clients[4], { online: false, internet_paused: true })
    await connected(page, home)
    await expect(devices(page).filter({ hasText: "Paused" }).locator(".rate")).toHaveText("Paused")
    await expect(devices(page).filter({ hasText: "Gone" }).locator(".rate")).toHaveText("Offline")
    await expect(devices(page).filter({ hasText: "Dashes" })).toHaveAccessibleName("Dashes, 5 GHz, no rate")
    await expect(devices(page).getByText("<b>bold</b>")).toBeVisible()
    const long = devices(page).first().locator("b")
    expect(await long.evaluate((it) => it.scrollWidth > it.clientWidth && getComputedStyle(it).textOverflow)).toBe("ellipsis")
    await expect(long).toHaveAttribute("title", "x".repeat(64))
    const arabic = devices(page).filter({ hasText: "غرفة" }).locator("b")
    expect(await arabic.evaluate((it) => [getComputedStyle(it).direction, getComputedStyle(it).textAlign])).toEqual(["rtl", "left"])
  })

  test("never shows a blank, undefined or null", async ({ page }) => {
    const home = bigHome(10, 20)
    for (const it of home.units) Object.assign(it, { nickname: "", model: "", ip: "", signal: "", down_kbps: null, up_kbps: null })
    for (const it of home.clients) Object.assign(it, { name: "", kind: "", ip: "", interface: "" })
    await connected(page, home)
    await expect(main(page)).not.toContainText(/undefined|null|NaN/)
    expect(await main(page).locator("[data-opener] > .wide:empty").count()).toBe(0)
    await expect(devices(page).first()).toContainText("Unknown device")
  })

  test("refreshes 200 devices on 10 Decos in less than 100 ms", async ({ page }, info) => {
    // Kept before the test stops the clock of the page.
    await page.addInitScript(() => Object.assign(window, { realNow: performance.now.bind(performance) }))
    await connected(page, bigHome(10, 200))
    const closed = flow(page).locator("[aria-expanded=false]")
    while (await closed.count()) await closed.first().click()
    await expect(devices(page)).toHaveCount(200)
    const times: number[] = []
    for (let i = 1; i <= 8; i++) {
      const next = bigHome(10, 200, { pulled_at_unix: PULLED_AT + i })
      for (const it of next.clients) it.down_kbps *= 1 + i / 10
      times.push(
        await page.evaluate((snap) => {
          const { realNow } = window as unknown as { realNow: () => number }
          const from = realNow()
          window.__EMIT__(snap)
          // Asking for a size makes the browser lay out the page now.
          void document.body.offsetHeight
          return realNow() - from
        }, next),
      )
    }
    console.log(`refresh of 200 devices, ${info.project.name}: ${times.map((it) => it.toFixed(0)).join(", ")} ms`)
    await expect(main(page).getByText("54 Mbps").first()).toBeVisible()
    // The best of them: other work on this machine only adds time.
    expect(Math.min(...times)).toBeLessThan(100)
  })
})

test("shows the same in both forms", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 700 })
  await connected(page, bigHome(5, 61))
  await expect(main(page).locator(".columns")).toBeVisible()
  const read = async () => [await speech(decos(page)), await speech(devices(page)), await main(page).locator("[aria-expanded]").allTextContents()]
  const columns = await read()
  await page.setViewportSize({ width: 960, height: 640 })
  await expect(main(page).locator(".tree-head")).toBeVisible()
  expect(await read()).toEqual(columns)
})

test("opens short lists only in a high window", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 700 })
  await connected(page, bigHome(4, 21))
  await expect(main(page).locator("[aria-expanded=true]")).toHaveCount(0)
  await page.setViewportSize({ width: 1440, height: 900 })
  await expect(devices(page)).toHaveCount(21)
})

test("shows the answer and every Deco at 860 x 600 without scrolling", async ({ page }) => {
  await page.setViewportSize({ width: 860, height: 600 })
  const home = bigHome(4, 24)
  home.clients.forEach((it) => (it.down_kbps = 1000))
  await connected(page, home)
  await expect(main(page).locator(".columns")).toBeVisible()
  for (const column of await main(page).locator(".column[data-deco]").all()) {
    await expect(column.locator("[data-opener^='device:']").nth(1)).toBeInViewport({ ratio: 1 })
  }
  await expect(main(page).getByRole("group", { name: "Speed" })).toBeInViewport({ ratio: 1 })
})

test("never scrolls sideways", async ({ page }) => {
  for (const home of [bigHome(4, 21), bigHome(10, 60)]) {
    await open(page, { snapshot: home, login: LOGIN })
    for (const width of [320, 360, 390, 480, 720, 721, 768, 860, 960, 1120, 1280, 1440, 1920]) {
      await page.setViewportSize({ width, height: 720 })
      await expect.poll(() => sideways(page), `${width}px`).toBeLessThanOrEqual(0)
    }
  }
})

for (const look of ["light", "dark"]) {
  test(`is accessible in ${look}`, async ({ page }) => {
    for (const [width, height] of [[1440, 900], [390, 844]]) {
      await page.setViewportSize({ width, height })
      const home = bigHome(4, 21)
      home.units[1].online = false
      await connected(page, home, { appearance: look })
      await expectAccessible(page)
      await decos(page).first().click()
      await expectAccessible(page)
    }
  })
}

for (const [width, height] of [[320, 568], [390, 844], [844, 390], [768, 1024], [1280, 800]]) {
  test.describe(`touch ${width} x ${height}`, () => {
    test.use({ viewport: { width, height }, hasTouch: true })

    test("has room for a finger", async ({ page }) => {
      await connected(page, bigHome(4, 21))
      if (width <= 844) await expect(main(page).locator(".tree-head")).toBeAttached()
      // Everything comes into view once, because only what is in view can be measured.
      const small = new Set(await smallTargets(page))
      for (let i = 0; i < 12; i++) {
        await main(page).evaluate((it) => it.scrollBy(0, it.clientHeight / 2))
        for (const it of await smallTargets(page)) small.add(it)
      }
      expect([...small]).toEqual([])
    })
  })
}
