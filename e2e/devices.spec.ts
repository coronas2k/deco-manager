import type { Page } from "@playwright/test"
import { away, client, connected, emit, expect, expectAccessible, pressBack, PULLED_AT, recordedSnapshot, signedOut, test, unit } from "./fixtures.ts"
import { bigHome, main, show, sideways, smallTargets, title } from "./pages.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"

const table = (page: Page) => page.getByRole("table", { name: "Devices" })
const rows = (page: Page) => table(page).locator("tbody tr:not(.offline)")
const offline = (page: Page) => table(page).getByRole("button", { name: /^\d+ offline$/ })
const row = (page: Page, name: string) => rows(page).filter({ has: page.getByRole("button", { name, exact: true }) })
const opener = (page: Page, name: string) => table(page).getByRole("button", { name, exact: true })
const names = (page: Page) => rows(page).getByRole("button").allTextContents()
const header = (page: Page, name: string) => table(page).getByRole("columnheader", { name })
const pills = (page: Page) => page.getByRole("group", { name: "Filter devices" }).getByRole("button")
const pill = (page: Page, name: RegExp) => pills(page).filter({ hasText: name })
const option = (page: Page, name: RegExp) => page.getByRole("menuitemcheckbox", { name })
const menu = (page: Page) => page.getByRole("menu")
const clear = (page: Page) => main(page).getByRole("button", { name: "Clear filters" })
const spoken = (page: Page) => main(page).getByRole("status")

async function openDevices(page: Page, snap: Partial<UiSnapshot> = {}): Promise<void> {
  await connected(page, snap)
  await show(page, "Devices")
}

/** The same, with the offline devices shown too. */
async function openAll(page: Page, snap: Partial<UiSnapshot> = {}): Promise<void> {
  await openDevices(page, snap)
  await offline(page).click()
  await expect(offline(page)).toHaveAttribute("aria-expanded", "true")
}

/** Opens a filter, chooses, and closes it again. */
async function choose(page: Page, filter: RegExp, ...options: RegExp[]): Promise<void> {
  await pill(page, filter).click()
  for (const name of options) await option(page, name).click()
  await page.keyboard.press("Escape")
  await expect(menu(page)).toHaveCount(0)
}

const three = (a: number, b: number, c: number) => [
  client({ mac: "01", name: "Anna", ip: "192.168.68.100", down_kbps: a, up_kbps: 0 }),
  client({ mac: "02", name: "Bert", ip: "192.168.68.9", down_kbps: b, up_kbps: 0 }),
  client({ mac: "03", name: "Carl", ip: "192.168.68.20", down_kbps: c, up_kbps: 0, online: c > 0 }),
]

const LONG = "W".repeat(64)
const ARABIC = "تلفاز غرفة المعيشة"
/** Everything that could break the lines of the table. */
function awkward(): UiSnapshot {
  const snap = bigHome(5, 61)
  snap.units[1].nickname = LONG
  snap.clients[0].name = LONG
  snap.clients[1].name = ARABIC
  snap.clients[1].unit_mac = snap.units[1].mac
  Object.assign(snap.clients[2], { name: "", kind: "", ip: "", interface: "", unit_mac: "gone", down_kbps: -1, up_kbps: -1 })
  return snap
}

test.describe("on a computer", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("lists every device once, with what the Deco reported", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 })
    await openAll(page)
    await expect(main(page)).toContainText("2 of 3 online")
    await expect(table(page).getByRole("columnheader")).toHaveText(
      ["Name", "Deco", "Link", "IP address", "MAC address", "Download", "Upload"],
    )
    await expect(rows(page)).toHaveCount(3)
    await expect(row(page, "Studio Tablet").getByRole("cell")).toHaveText(
      ["Studio Tablet", /^Study/, "5 GHz", "192.168.68.68", "7E-A9-E3-BF-A7-16", "19 Mbps", "2.1 Mbps"],
    )
    await expect(row(page, "Smart Plug").getByRole("cell").nth(5)).toHaveText("Offline")
    await expect(row(page, "Smart Plug").getByRole("cell").nth(6)).toHaveText("—")
    // Blocked devices are in Settings.
    await expect(main(page)).not.toContainText("Unknown Phone")
    await expectAccessible(page)
  })

  test("says what was not reported", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 })
    await openDevices(page, awkward())
    const unknown = row(page, "Unknown device")
    await expect(unknown.getByRole("cell")).toHaveText(
      ["Unknown device", /^Not reported/, "Not reported", "Not reported", /^02:/, /No rate/, /No rate/],
    )
    // Without a name it stands last.
    await expect(rows(page).last().getByRole("button")).toHaveText("Unknown device")
    await choose(page, /^Deco/, /^Not reported/)
    expect(await names(page)).toEqual(["Unknown device"])
  })

  test("an Arabic name starts at the left edge, and HTML stays text", async ({ page }) => {
    await openDevices(page, { clients: [client({ mac: "1", name: ARABIC }), client({ mac: "2", name: "<b>x</b>" })] })
    await expect(opener(page, "<b>x</b>")).toBeVisible()
    const gap = await opener(page, ARABIC).evaluate((it) => {
      const text = document.createRange()
      text.selectNodeContents(it.querySelector("b")!)
      return text.getBoundingClientRect().left - it.querySelector("svg")!.getBoundingClientRect().right
    })
    expect(gap).toBeLessThan(14)
  })

  test("sorts with the headers, also by keyboard", async ({ page }) => {
    await openAll(page, { clients: [...three(10, 30, 20), client({ mac: "04", name: "Dora", online: false, down_kbps: 99 })] })
    await expect(header(page, "Name")).toHaveAttribute("aria-sort", "ascending")
    await header(page, "IP address").getByRole("button").click()
    await expect(table(page).locator("[aria-sort]")).toHaveCount(1)
    await expect(header(page, "IP address")).toHaveAttribute("aria-sort", "ascending")
    expect((await names(page)).slice(0, 2)).toEqual(["Bert", "Carl"])
    await header(page, "Download").getByRole("button").focus()
    await page.keyboard.press("Enter")
    await expect(header(page, "Download")).toHaveAttribute("aria-sort", "descending")
    expect(await names(page)).toEqual(["Bert", "Carl", "Anna", "Dora"])
    await page.keyboard.press("Enter")
    await expect(header(page, "Download")).toHaveAttribute("aria-sort", "ascending")
    expect(await names(page)).toEqual(["Anna", "Carl", "Bert", "Dora"])
    // Another page does not forget it.
    await show(page, "Messages")
    await show(page, "Devices")
    await expect(header(page, "Download")).toHaveAttribute("aria-sort", "ascending")
  })

  test("rows change places only for a reason, and the focus stays on its row", async ({ page }) => {
    await connected(page, { clients: three(10, 20, 30) }, { nextPull: recordedSnapshot({ clients: three(40, 5, 30), pulled_at_unix: PULLED_AT + 4 }) })
    await show(page, "Devices")
    await header(page, "Download").getByRole("button").click()
    expect(await names(page)).toEqual(["Carl", "Bert", "Anna"])
    // An automatic refresh: other numbers in the same places.
    await emit(page, recordedSnapshot({ clients: three(90, 20, 30), pulled_at_unix: PULLED_AT + 1 }))
    await expect(row(page, "Anna")).toContainText("90 kbps")
    expect(await names(page)).toEqual(["Carl", "Bert", "Anna"])
    // A press on Refresh sorts again.
    await opener(page, "Carl").focus()
    await page.getByRole("button", { name: "Refresh data now" }).evaluate((it: HTMLElement) => it.click())
    await page.clock.runFor(100)
    await expect.poll(() => names(page)).toEqual(["Anna", "Carl", "Bert"])
    await expect(opener(page, "Carl")).toBeFocused()
    // So does a device that goes offline. With the count open it keeps the focus.
    await emit(page, recordedSnapshot({ clients: [...three(40, 5, 30), client({ mac: "04", name: "Dora", online: false })], pulled_at_unix: PULLED_AT + 4 }))
    await offline(page).click()
    await opener(page, "Carl").focus()
    await emit(page, recordedSnapshot({ clients: three(1, 50, 0), pulled_at_unix: PULLED_AT + 5 }))
    await expect.poll(() => names(page)).toEqual(["Bert", "Anna", "Carl"])
    await expect(opener(page, "Carl")).toBeFocused()
    await expect(offline(page)).toHaveText("1 offline")
  })

  test("offline devices wait behind a count, below the others", async ({ page }) => {
    const clients = [
      client({ mac: "01", name: "Anna", online: false }),
      client({ mac: "02", name: "Bert" }),
      client({ mac: "03", name: "Carl", online: false, kind: "tv", interface: "" }),
      client({ mac: "04", name: "Dora" }),
    ]
    await openDevices(page, { clients })
    await expect(main(page)).toContainText("2 of 4 online")
    expect(await names(page)).toEqual(["Bert", "Dora"])
    await expect(offline(page)).toHaveText("2 offline")
    await expect(offline(page)).toHaveAttribute("aria-expanded", "false")
    await offline(page).focus()
    await page.keyboard.press("Enter")
    expect(await names(page)).toEqual(["Bert", "Dora", "Anna", "Carl"])
    await expect(offline(page)).toBeFocused()
    await expect(row(page, "Carl").getByRole("cell").nth(2)).toHaveText("Not reported")
    await expectAccessible(page)
    // The other way round they still come last, and another page does not close them.
    await header(page, "Name").getByRole("button").click()
    expect(await names(page)).toEqual(["Dora", "Bert", "Carl", "Anna"])
    await show(page, "Messages")
    await show(page, "Devices")
    await expect(rows(page)).toHaveCount(4)
    await offline(page).click()
    await expect(rows(page)).toHaveCount(2)
    // Without an online one, or when the user asks for them, there is nothing to hide them behind.
    await choose(page, /^Type/, /^TV/)
    expect(await names(page)).toEqual(["Carl"])
    await expect(offline(page)).toHaveCount(0)
    await clear(page).click()
    await choose(page, /^Status/, /^Active/, /^Offline/)
    await expect(rows(page)).toHaveCount(4)
    await expect(offline(page)).toHaveCount(0)
  })

  test("a row with the focus that goes behind the closed count hands it to the title", async ({ page }) => {
    await openDevices(page, { clients: three(10, 20, 30) })
    await opener(page, "Carl").focus()
    await emit(page, recordedSnapshot({ clients: three(10, 20, 0), pulled_at_unix: PULLED_AT + 1 }))
    await expect(opener(page, "Carl")).toHaveCount(0)
    await expect(title(page)).toBeFocused()
  })

  test("a row opens its panel, and the focus returns to it", async ({ page }) => {
    await openAll(page)
    await opener(page, "Smart Plug").click()
    await expect(opener(page, "Smart Plug")).toHaveAttribute("aria-pressed", "true")
    await expect(row(page, "Smart Plug")).toHaveAttribute("data-state", "selected")
    await page.keyboard.press("Escape")
    await expect(opener(page, "Smart Plug")).toHaveAttribute("aria-pressed", "false")
    await expect(opener(page, "Smart Plug")).toBeFocused()
    // Anywhere else in the row.
    await row(page, "Studio Tablet").getByText("5 GHz", { exact: true }).click()
    await expect(opener(page, "Studio Tablet")).toHaveAttribute("aria-pressed", "true")
  })

  test("a press that selects an address opens nothing", async ({ page }) => {
    await openDevices(page)
    await row(page, "Studio Tablet").getByText("192.168.68.68").dblclick()
    // The first press opens the panel, the second one closes it. Dragging does neither.
    const box = (await row(page, "Workstation ETH").getByText("192.168.68.81").boundingBox())!
    await page.keyboard.press("Escape")
    await page.mouse.move(box.x + 1, box.y + box.height / 2)
    await page.mouse.down()
    await page.mouse.move(box.x + 60, box.y + box.height / 2, { steps: 4 })
    await page.mouse.up()
    expect(await page.evaluate(() => String(getSelection()))).not.toBe("")
    await expect(opener(page, "Workstation ETH")).toHaveAttribute("aria-pressed", "false")
  })

  test("the header stays in view and does not cover the row with the focus", async ({ page }) => {
    await openAll(page, bigHome(5, 61))
    await opener(page, "Device 61").focus()
    const top = (await main(page).boundingBox())!.y
    const bottom = async () => {
      const box = (await header(page, "Name").boundingBox())!
      expect(Math.abs(box.y - top)).toBeLessThan(2)
      return box.y + box.height
    }
    for (let i = 60; i > 35; i--) {
      await opener(page, `Device ${i}`).focus()
      const box = (await opener(page, `Device ${i}`).boundingBox())!
      expect(box.y).toBeGreaterThanOrEqual((await bottom()) - 1)
    }
  })

  test("never scrolls sideways, and has room for the MAC address where it says", async ({ page }) => {
    await openDevices(page, awkward())
    for (const open of [false, true]) {
      if (open) await opener(page, ARABIC).click()
      for (const width of [721, 768, 860, 960, 1120, 1179, 1180, 1280, 1439, 1440, 1920]) {
        await page.setViewportSize({ width, height: 700 })
        await expect.poll(() => sideways(page), `${width}`).toBeLessThanOrEqual(0)
        // With a panel open it depends on the panel, which other tests cover.
        if (!open) await expect(header(page, "MAC address")).toBeVisible({ visible: width >= 1180 })
      }
    }
    const name = opener(page, LONG).locator("b")
    expect(await name.evaluate((it) => it.scrollWidth > it.clientWidth)).toBe(true)
    await expect(name).toHaveAttribute("title", LONG)
  })

  test("filters add up in one pill and narrow down together", async ({ page }) => {
    await openAll(page, bigHome(3, 21))
    await expect(pills(page)).toHaveText([/^Deco/, /^Type/, /^Link/, /^Status/])
    await pill(page, /^Deco/).click()
    await expect(page.getByRole("menuitemcheckbox")).toHaveText([/Main Hall\s*7/, /Deco 2\s*7/, /Deco 3\s*7/])
    await option(page, /^Main Hall/).click()
    // The menu stays open, and the page follows at once.
    await expect(rows(page)).toHaveCount(7)
    await expect(pill(page, /Deco/)).toHaveText(/Deco\s*Main Hall/)
    await option(page, /^Deco 2/).click()
    await expect(rows(page)).toHaveCount(14)
    await expect(pill(page, /Deco/)).toHaveText(/Deco\s*2/)
    await expect(option(page, /^Deco 2/)).toHaveAttribute("aria-checked", "true")
    await page.keyboard.press("Escape")
    await pill(page, /^Status/).click()
    const offline = option(page, /^Offline/)
    const given = Number((await offline.textContent())!.match(/\d+$/)![0])
    await offline.click()
    await expect(rows(page)).toHaveCount(given)
    await expect(main(page).getByText(`${given} of 21 devices`).last()).toBeVisible()
    await expect(spoken(page)).toHaveText(`${given} of 21 devices`)
    await expectAccessible(page)
    await page.keyboard.press("Escape")
    // Sorting works on what is left.
    await header(page, "Name").getByRole("button").click()
    await expect(rows(page)).toHaveCount(given)
  })

  test("clears the filters, and says when nothing is left", async ({ page }) => {
    await openAll(page)
    await choose(page, /^Type/, /^Tablet/)
    const before = await pills(page).first().evaluate((it) => it.getBoundingClientRect().top)
    await choose(page, /^Status/, /^Offline 0|^Offline\s*0/)
    await expect(main(page)).toContainText("No device matches these filters.")
    await expect(table(page)).toHaveCount(0)
    await expect(pills(page)).toHaveCount(4)
    await expectAccessible(page)
    await clear(page).click()
    await expect(rows(page)).toHaveCount(3)
    await expect(title(page)).toBeFocused()
    await expect(spoken(page)).toHaveText("")
    await expect(main(page)).toContainText("2 of 3 online")
    // Nothing moved on the way.
    expect(await pills(page).first().evaluate((it) => it.getBoundingClientRect().top)).toBe(before)
  })

  test("filters stay through a refresh and on other pages, and go with the home, as does the open list", async ({ page }) => {
    await openAll(page)
    await choose(page, /^Status/, /^Active/)
    await expect(rows(page)).toHaveCount(2)
    const words = await spoken(page).textContent()
    const clients = recordedSnapshot().clients.map((it) => ({ ...it, down_kbps: it.name === "Studio Tablet" ? 5 : 0, up_kbps: 0 }))
    await emit(page, recordedSnapshot({ clients, pulled_at_unix: PULLED_AT + 3 }))
    // The table follows the filter, and nothing is read out.
    await expect.poll(() => names(page)).toEqual(["Studio Tablet"])
    await expect(spoken(page)).toHaveText(words!)
    await show(page, "Messages")
    await show(page, "Devices")
    await expect(pill(page, /^Status/)).toHaveText(/Status\s*Active/)
    await emit(page, signedOut())
    await emit(page, recordedSnapshot())
    await show(page, "Devices")
    await expect(clear(page)).toHaveCount(0)
    await expect(offline(page)).toHaveAttribute("aria-expanded", "false")
  })

  test("the pills work with the keyboard alone", async ({ page }) => {
    await openDevices(page)
    await pill(page, /^Type/).focus()
    await page.keyboard.press("ArrowDown")
    await expect(option(page, /^IoT/)).toBeFocused()
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("Space")
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("Space")
    await expect(pill(page, /^Type/)).toHaveText(/Type\s*2/)
    await page.keyboard.press("Escape")
    await expect(menu(page)).toHaveCount(0)
    await expect(pill(page, /^Type/)).toBeFocused()
  })

  test("Escape closes the menu and leaves the panel open", async ({ page }) => {
    // Narrower, the panel lies over the filters and gives way to them.
    await page.setViewportSize({ width: 1440, height: 900 })
    await openDevices(page)
    await opener(page, "Studio Tablet").click()
    await pill(page, /^Type/).focus()
    await page.keyboard.press("Enter")
    await expect(menu(page)).toBeVisible()
    await page.keyboard.press("Escape")
    await expect(menu(page)).toHaveCount(0)
    await expect(opener(page, "Studio Tablet")).toHaveAttribute("aria-pressed", "true")
  })

  test("tells not reported and none apart", async ({ page }) => {
    await openDevices(page, { clients: [], clients_reported: false })
    await expect(main(page)).toContainText("Devices not reported")
    await expect(pills(page)).toHaveCount(0)
    await emit(page, recordedSnapshot({ clients: [] }))
    await expect(main(page)).toContainText("No devices were reported.")
    await expect(pills(page)).toHaveCount(0)
  })

  test("speaks of old data in the past tense", async ({ page }) => {
    await openDevices(page)
    await choose(page, /^Type/, /^Tablet/)
    await emit(page, away({ state: "paused" }))
    await expect(pill(page, /^Type/)).toHaveText(/Type\s*Tablet/)
    await clear(page).click()
    await expect(main(page)).toContainText("2 of 3 were online")
  })

  test("shows and filters 200 devices", async ({ page }) => {
    await openAll(page, bigHome(10, 200))
    await expect(rows(page)).toHaveCount(200)
    await choose(page, /^Type/, /^Laptop/)
    await expect(rows(page)).toHaveCount(29)
    await header(page, "Upload").getByRole("button").click()
    await expect(rows(page)).toHaveCount(29)
  })
})

test.describe("on a phone", () => {
  // Only the Android app listens to Back.
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, userAgent: "Mozilla/5.0 (Linux; Android 14) Chrome/120" })

  const sort = (page: Page) => page.getByRole("button", { name: /^Sort: / })

  test("shows two lines per device and keeps the roles of a table", async ({ page }) => {
    await openDevices(page)
    const tablet = row(page, "Studio Tablet")
    await expect(tablet).toContainText("Study, 5 GHz")
    await expect(tablet.getByRole("cell")).toHaveCount(4)
    await expect(tablet.getByText("19 Mbps")).toBeVisible()
    await expect(tablet.getByText("2.1 Mbps")).toBeHidden()
    await expect(header(page, "Name")).toBeHidden()
    await expectAccessible(page)
  })

  test("says only once that neither the Deco nor the link was reported", async ({ page }) => {
    const unknown = { online: false, ip: "", unit_mac: "", interface: "" }
    await openAll(page, {
      clients: [client({ mac: "01", name: "On" }), client({ mac: "02", name: "Off", ...unknown }), client({ mac: "03", name: "Half", ...unknown, interface: "band5" })],
    })
    await expect(row(page, "Off").getByRole("cell").nth(1)).toHaveText("Not reported")
    await expect(row(page, "Half").getByRole("cell").nth(1)).toHaveText("Not reported, 5 GHz")
  })

  test("sorts with a sheet, and then shows what it sorts by", async ({ page }) => {
    await openAll(page)
    await sort(page).tap()
    await expect(menu(page)).toHaveAttribute("data-presentation", "sheet")
    await expect(page.getByRole("menuitemradio")).toHaveText(["Name", "Deco", "Link", "IP address", "Download", "Upload"])
    await expect(menu(page).getByText("Sort", { exact: true })).toBeVisible()
    await page.getByRole("menuitemradio", { name: "Upload" }).tap()
    await expect(menu(page)).toHaveCount(0)
    await expect(sort(page)).toHaveAccessibleName("Sort: Upload")
    expect(await names(page)).toEqual(["Studio Tablet", "Workstation ETH", "Smart Plug"])
    await expect(row(page, "Studio Tablet").getByText("2.1 Mbps")).toBeVisible()
    await expect(row(page, "Studio Tablet").getByText("19 Mbps")).toBeHidden()
  })

  test("offers the MAC address only while it sorts by it", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 })
    await openDevices(page)
    await header(page, "MAC address").getByRole("button").click()
    await page.setViewportSize({ width: 390, height: 844 })
    await expect(sort(page)).toHaveAccessibleName("Sort: MAC address")
    await sort(page).tap()
    await expect(page.getByRole("menuitemradio")).toHaveCount(7)
  })

  for (const [name, size] of [["upright", [390, 844]], ["on its side", [844, 390]]] as const) {
    test(`Back closes the sheet of a phone ${name}`, async ({ page }) => {
      await page.setViewportSize({ width: size[0], height: size[1] })
      await openDevices(page)
      await pill(page, /^Link/).tap()
      await expect(menu(page)).toHaveAttribute("data-presentation", "sheet")
      // It slides in from below.
      await expect.poll(async () => {
        const box = (await menu(page).boundingBox())!
        return [Math.round(box.width), Math.round(box.y + box.height)]
      }).toEqual([size[0], size[1]])
      await option(page, /^5 GHz/).tap()
      await expect(menu(page)).toBeVisible()
      expect(await smallTargets(page)).toEqual([])
      expect(await pressBack(page)).toBe(true)
      await expect(menu(page)).toHaveCount(0)
      await expect(title(page)).toHaveText("Devices")
      await expect(rows(page)).toHaveCount(1)
      await pressBack(page)
      await expect(title(page)).not.toHaveText("Devices")
    })
  }

  for (const width of [320, 360, 390]) {
    test(`keeps the filters in one line at ${width}px, and the list in its place`, async ({ page }) => {
      await page.setViewportSize({ width, height: 700 })
      await openDevices(page, awkward())
      const top = () => rows(page).first().evaluate((it) => it.getBoundingClientRect().top)
      const lines = () => pills(page).evaluateAll((all) => new Set(all.map((it) => it.getBoundingClientRect().top)).size)
      const reach = () => pills(page).evaluateAll((all) => Math.max(...all.map((it) => it.getBoundingClientRect().right)))
      const before = await top()
      expect(await lines()).toBe(1)
      for (const [at, name] of [LONG, "Laptop", "2.4 GHz", "Idle"].entries()) {
        await pills(page).nth(at).tap()
        await page.getByRole("menuitemcheckbox", { name: new RegExp(`^${name.replace(".", "\\.")}`) }).tap()
        await page.keyboard.press("Escape")
        await expect(menu(page)).toHaveCount(0)
        expect(await lines(), name).toBe(1)
        expect(await reach(), name).toBeLessThanOrEqual(width - 16 + 0.5)
        if ((await rows(page).count()) > 0) expect(await top(), name).toBe(before)
      }
      // The name of the title is still there for a screen reader.
      await expect(pills(page).nth(3)).toHaveAccessibleName("Status Idle")
      expect(await smallTargets(page)).toEqual([])
      await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
      await main(page).getByRole("button", { name: /^Clear/ }).tap()
      await expect(title(page)).toBeFocused()
      expect(await top()).toBe(before)
      await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
      expect(await smallTargets(page)).toEqual([])
    })
  }

  test("the whole row takes the press", async ({ page }) => {
    await openDevices(page)
    await row(page, "Studio Tablet").getByText("192.168.68.68").tap({ force: true })
    await expect(opener(page, "Studio Tablet")).toHaveAttribute("aria-pressed", "true")
    expect(await pressBack(page)).toBe(true)
    await expect(opener(page, "Studio Tablet")).toBeFocused()
  })
})

test.describe("on a tablet", () => {
  test.use({ viewport: { width: 1024, height: 768 }, hasTouch: true, isMobile: true })

  test("has the table, with room for a finger", async ({ page }) => {
    await openDevices(page, { units: [unit({ mac: "u1", main: true })] })
    await expect(header(page, "Name")).toBeVisible()
    await choose(page, /^Type/, /^Tablet/)
    expect(await smallTargets(page)).toEqual([])
    await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
  })
})
