import type { Page } from "@playwright/test"
import { away, connected, emit, expect, recordedSnapshot, test } from "./fixtures.ts"
import { bigHome, main, panel, sideways, smallTargets } from "./pages.ts"

/** The rows of the panel: label with its caption, then the value without its copy button. */
const rows = (page: Page) =>
  panel(page).locator(".row").evaluateAll((all) =>
    all.map((it) => {
      const text = (part: Element) => [...part.childNodes].map((node) => node.textContent?.trim()).filter(Boolean).join(" | ")
      return `${text(it.querySelector("dt")!)}: ${it.querySelector("dd")!.textContent!.replace(/Copy .*/, "")}`
    }),
  )
const device = (page: Page, name: string) => main(page).getByRole("button", { name: new RegExp(`^${name}\\b.*,`) })
const deco = (page: Page, name: string) => main(page).locator("[data-opener^='deco:']").filter({ hasText: name })
const openCounts = async (page: Page) => {
  const closed = main(page).locator("[aria-expanded=false]")
  while (await closed.count()) await closed.first().click()
}

test.describe("desktop", () => {
  test.use({ viewport: { width: 1440, height: 900 } })

  test("shows every field of a device in order", async ({ page }) => {
    await connected(page)
    await device(page, "Studio Tablet").click()
    await expect(panel(page).getByRole("heading", { level: 2 })).toHaveText("Studio Tablet")
    await expect(panel(page)).toContainText("Tablet, online")
    expect(await rows(page)).toEqual([
      "Download: 19 Mbps",
      "Upload: 2.1 Mbps",
      "Path: Internet → Main Hall → Study",
      "Link: 5 GHz",
      "IP address: 192.168.68.68",
      "MAC address | Private MAC: 7E-A9-E3-BF-A7-16",
      "Internet access: Allowed",
      "Priority: On",
    ])
    await expect(panel(page).getByRole("button", { name: /^Copy/ })).toHaveCount(2)
    await device(page, "Smart Plug").click()
    await expect(panel(page)).toContainText("IoT, offline")
    expect((await rows(page)).slice(0, 2)).toEqual(["Download: - -No rate", "Upload: - -No rate"])
    expect(await rows(page)).toContain("Internet access: Paused")
  })

  test("names the router in the path of an access point", async ({ page }) => {
    await connected(page, { mode: "AP" })
    await device(page, "Studio Tablet").click()
    expect(await rows(page)).toContain("Path: Internet → Router → Main Hall → Study")
  })

  test("shows every field of a Deco in order", async ({ page }) => {
    const { units } = recordedSnapshot()
    Object.assign(units[2], { need_upgrade: true, new_version: "1.3.6", signal: "2.4 GHz 2 · 5 GHz 4", down_kbps: 9000, up_kbps: null })
    await connected(page, { units })
    await deco(page, "Main Hall").click()
    await expect(panel(page)).toContainText("Main Deco, online")
    expect(await rows(page)).toEqual([
      "Download: 28 Mbps",
      "Upload: 4.2 Mbps",
      "CPU: 14%",
      "RAM: 50%",
      "Model: BE63",
      "Hardware: 2.0",
      "Firmware: 1.3.5 Build 26071712 Rel. 18941",
      "IP address: 192.168.68.1",
      "MAC address: AA-11-22-33-44-01",
      "Devices online: 1",
    ])
    await deco(page, "Loft").click()
    await expect(panel(page)).toContainText("Satellite, online")
    expect(await rows(page)).toEqual([
      "Download: 9.0 Mbps",
      "Upload: Not reported",
      "Connected through: Study",
      "2.4 GHz signal: 2 of 3",
      "5 GHz signal: 4",
      "Model: BE63",
      "Hardware: 2.0",
      "Firmware: 1.3.5 Build 26071712 Rel. 18941",
      "Update | Install it from the TP-Link Deco app.: 1.3.6 is ready",
      "IP address: 192.168.68.3",
      "MAC address: AA-11-22-33-44-03",
      "Devices online: 0",
    ])
    await panel(page).getByRole("button", { name: "Study" }).click()
    await expect(panel(page)).toHaveAccessibleName("Study")
    await expect(panel(page).getByRole("heading", { level: 2 })).toBeFocused()
  })

  test("says what was not reported, and never leaves a blank", async ({ page }) => {
    const snap = recordedSnapshot({ clients_reported: false })
    const empty = { model: "", ip: "", hardware: "", firmware: "", signal: "", cpu: null, mem: null, parent_mac: "" }
    for (const it of snap.units) Object.assign(it, empty)
    await connected(page, snap)
    await deco(page, "Main Hall").click()
    const all = (await rows(page)).join("\n")
    expect(all).toContain("CPU: Not reported\nRAM: Not reported\nModel: Not reported")
    expect(all).toContain("Devices online: Not reported")
    expect(all).toContain("Download: 28 Mbps")
    await deco(page, "Study").click()
    expect(await rows(page)).toEqual(expect.arrayContaining(["Connected through: Not reported", "Signal: Not reported"]))
    expect((await rows(page)).filter((it) => /: $|undefined|null/.test(it))).toEqual([])
  })

  test("keeps the last values of a device that is gone", async ({ page }) => {
    await connected(page)
    await device(page, "Studio Tablet").click()
    const before = await rows(page)
    const { clients } = recordedSnapshot()
    await emit(page, recordedSnapshot({ clients: clients.slice(1) }))
    await expect(panel(page)).toContainText("No longer reported by the Deco")
    expect(await rows(page)).toEqual(before)
    await emit(page, recordedSnapshot())
    await expect(panel(page)).toContainText("Tablet, online")
  })

  test("says when old values were read", async ({ page }) => {
    await connected(page, away({ state: "paused" }))
    await openCounts(page)
    await device(page, "Studio Tablet").click()
    await expect(panel(page)).toContainText("Tablet, online at 18:30:00")
    await deco(page, "Study").click()
    await expect(panel(page)).toContainText("Satellite, online at 18:30:00")
  })

  test("survives a refresh with its place and the focus", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 490 })
    await connected(page, bigHome(4, 60))
    const row = device(page, "Device 9")
    await row.click()
    await row.focus()
    await main(page).evaluate((it) => it.scrollTo(0, 120))
    await panel(page).evaluate((it) => it.scrollTo(0, 15))
    const next = bigHome(4, 60)
    for (const it of next.clients) it.down_kbps *= 2
    await emit(page, next)
    await expect(panel(page)).toContainText("16 Mbps")
    await expect(row).toBeFocused()
    await expect(row).toHaveAttribute("aria-pressed", "true")
    expect([await main(page).evaluate((it) => it.scrollTop), await panel(page).evaluate((it) => it.scrollTop)]).toEqual([120, 15])
  })

  test("closes with Escape and with its button, and gives the focus back", async ({ page }) => {
    await connected(page)
    for (const close of [() => page.keyboard.press("Escape"), () => panel(page).getByRole("button", { name: "Close" }).click()]) {
      await device(page, "Workstation").click()
      await close()
      await expect(panel(page)).toHaveCount(0)
      await expect(device(page, "Workstation")).toBeFocused()
    }
  })

  test("wraps a long name", async ({ page }) => {
    const { clients } = recordedSnapshot()
    clients[0].name = "x".repeat(64)
    await connected(page, { clients })
    await device(page, "x{64}").click()
    const heading = panel(page).getByRole("heading", { level: 2 })
    expect(await heading.evaluate((it) => it.scrollWidth <= it.clientWidth && it.clientHeight > 40)).toBe(true)
  })
})

test("stands beside the columns only while they fit", async ({ page }) => {
  await connected(page, bigHome(4, 21))
  const width = () => main(page).evaluate((it) => it.clientWidth)
  for (const [size, decos, over] of [[1179, 4, true], [1180, 4, false], [1280, 6, true], [1440, 5, false]] as const) {
    await page.setViewportSize({ width: size, height: 800 })
    await emit(page, bigHome(decos, 21))
    const before = await width()
    await deco(page, "Main Hall").click()
    expect((await width()) === before, `${size}px with ${decos} Decos`).toBe(over)
    await expect(main(page).locator(".columns")).toBeVisible()
    await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
    await page.keyboard.press("Escape")
  }
})

for (const width of [320, 390]) {
  test.describe(`phone ${width}`, () => {
    test.use({ viewport: { width, height: 568 }, hasTouch: true })

    test("covers the page and returns to the same row", async ({ page }) => {
      await connected(page, bigHome(4, 40))
      const row = device(page, "Device 15")
      await row.scrollIntoViewIfNeeded()
      const at = await main(page).evaluate((it) => it.scrollTop)
      expect(at).toBeGreaterThan(0)
      await row.click()
      const box = (await panel(page).boundingBox())!
      expect([box.x, box.width]).toEqual([0, width])
      await expect(panel(page).getByRole("heading", { level: 2 })).toBeFocused()
      expect(await smallTargets(page)).toEqual([])
      await panel(page).getByRole("button", { name: "Close" }).click()
      await expect(row).toBeFocused()
      expect(await main(page).evaluate((it) => it.scrollTop)).toBe(at)
      await deco(page, "Deco 3").click()
      expect(await smallTargets(page)).toEqual([])
    })
  })
}
