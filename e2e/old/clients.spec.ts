import type { Page } from "@playwright/test"
import type { UiSnapshot } from "../../src/bindings/UiSnapshot.ts"
import {
  client,
  connected,
  emit,
  expect,
  expectAccessible,
  PULLED_AT,
  recordedSnapshot,
  smallTargets,
  test,
  unit,
} from "../fixtures.ts"
import { main, nav, show, title } from "./pages.ts"

const search = (page: Page) => page.getByRole("searchbox", { name: "Filter clients" })
/** The rows of the list, without the entries of the filters. */
const rows = (page: Page) => page.getByRole("listbox").getByRole("option")
const option = (page: Page, name: string | RegExp) => page.getByRole("option", { name })
const details = (page: Page) => page.getByRole("region", { name: "Details" })
const group = (page: Page, name: RegExp) => main(page).getByRole("button", { name })
const names = (page: Page) => rows(page).locator("bdi:first-child").evaluateAll((all) => all.map((it) => it.textContent))
const count = (page: Page) => page.getByText(/^Showing/).first()

const many = (total: number, changes: (i: number) => Parameters<typeof client>[0] = () => ({})) =>
  Array.from({ length: total }, (_, i) =>
    client({ mac: `M${i}`, name: `Client ${i}`, ip: `192.168.68.${i % 250}`, ...changes(i) }),
  )

async function openClients(page: Page, changes: Partial<UiSnapshot> = {}): Promise<void> {
  await connected(page, changes)
  await show(page, "Clients")
}

test.describe("beside the detail", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("opens the online clients and shows the first one", async ({ page }) => {
    await openClients(page)
    await expect(group(page, /^Online 2$/)).toHaveAttribute("aria-expanded", "true")
    await expect(group(page, /^Offline 1$/)).toHaveAttribute("aria-expanded", "false")
    await expect(group(page, /^Blocked 1$/)).toHaveAttribute("aria-expanded", "false")
    await expect(count(page)).toHaveText("Showing 3 of 3")
    await expect(page.getByRole("listbox").getByRole("option", { selected: true })).toHaveText(/Studio Tablet/)
    await expect(details(page).getByRole("heading", { level: 2 }).first()).toHaveText("Studio Tablet")
    await expect(details(page)).toContainText("Tablet · Online")
    await expect(details(page)).toContainText("Private MAC")
    await expect(details(page)).toContainText("192.168.68.68")
  })

  test("searches name, address, type and link", async ({ page }) => {
    await openClients(page)
    for (const [text, name] of [
      ["wORKstation", "Workstation ETH"],
      ["68.81", "Workstation ETH"],
      ["7e-a9-e3", "Studio Tablet"],
      ["tablet", "Studio Tablet"],
      ["wired", "Workstation ETH"],
    ]) {
      await search(page).fill(text)
      expect(await names(page)).toEqual([name])
      await expect(count(page)).toHaveText("Showing 1 of 3")
    }
    await page.keyboard.press("Escape")
    await expect(search(page)).toHaveValue("")
    await expect(count(page)).toHaveText("Showing 3 of 3")
    await search(page).fill("x")
    await page.getByRole("button", { name: "Clear search" }).click()
    await expect(search(page)).toBeFocused()
    await expect(search(page)).toHaveValue("")
  })

  test("reads the count out once, after the typing", async ({ page }) => {
    await openClients(page)
    const spoken = main(page).getByRole("status").filter({ hasText: "Showing" })
    await search(page).pressSequentially("tablet")
    await expect(spoken).toHaveCount(0)
    await page.clock.runFor(600)
    await expect(spoken).toHaveText("Showing 1 of 3")
  })

  test("combines the unit, the status and the search", async ({ page }) => {
    await openClients(page)
    const units = page.getByRole("combobox", { name: "Filter by Deco unit" })
    const states = page.getByRole("combobox", { name: "Filter by status" })
    await expect(units.getByRole("option")).toHaveText(["All Decos", "Main Hall", "Study", "Loft"])
    await units.selectOption("Loft")
    await expect(count(page)).toHaveText("Showing 1 of 3")
    await expect(group(page, /^Blocked/)).toHaveCount(0)
    await units.selectOption("All Decos")
    await states.selectOption("Offline")
    await expect(group(page, /^Offline 1$/)).toHaveAttribute("aria-expanded", "true")
    await expect(group(page, /^Online/)).toHaveCount(0)
    await search(page).fill("tablet")
    await expect(page.getByText("No matching clients")).toBeVisible()
    await page.getByRole("button", { name: "Clear filters" }).click()
    await expect(count(page)).toHaveText("Showing 3 of 3")
    await expect(states).toHaveValue("all")
  })

  test("sorts by each key in both directions", async ({ page }) => {
    const clients = [
      client({ mac: "03", name: "Bravo", kind: "pc", ip: "192.168.68.20", interface: "wired", down_kbps: 10, up_kbps: 1 }),
      client({ mac: "02", name: "alpha", kind: "tablet", ip: "192.168.68.100", interface: "band5", down_kbps: 30, up_kbps: 2 }),
      client({ mac: "01", name: "Charlie", kind: "phone", ip: "192.168.68.3", interface: "band2_4", down_kbps: 20, up_kbps: 3 }),
    ]
    await openClients(page, { clients })
    const sort = page.getByRole("combobox", { name: "Sort by" })
    const turn = page.getByRole("button", { name: /^Sort (as|des)cending$/ })
    for (const [label, direction, order] of [
      ["Name", "Sort ascending", ["alpha", "Bravo", "Charlie"]],
      ["IP address", "Sort ascending", ["Charlie", "Bravo", "alpha"]],
      ["MAC address", "Sort ascending", ["Charlie", "alpha", "Bravo"]],
      ["Download", "Sort descending", ["alpha", "Charlie", "Bravo"]],
      ["Upload", "Sort descending", ["Charlie", "alpha", "Bravo"]],
    ] as const) {
      await sort.selectOption(label)
      await expect(turn).toHaveAccessibleName(direction)
      expect(await names(page), label).toEqual(order)
      await turn.click()
      expect(await names(page), `${label} turned`).toEqual([...order].reverse())
    }
    for (const label of ["Type", "Connection"]) {
      await sort.selectOption(label)
      const order = await names(page)
      await turn.click()
      expect(await names(page)).toEqual(order.reverse())
    }
  })

  test("moves with the arrow keys, and the detail follows", async ({ page }) => {
    await openClients(page)
    await option(page, /Studio Tablet/).focus()
    await page.keyboard.press("ArrowDown")
    await expect(option(page, /Workstation ETH/)).toBeFocused()
    await expect(details(page).getByRole("heading").first()).toHaveText("Workstation ETH")
    await page.keyboard.press("Control+f")
    await expect(search(page)).toBeFocused()
  })

  test("keeps the choice, the scroll position and the focus during a refresh", async ({ page }) => {
    await openClients(page, { clients: many(60, (i) => ({ down_kbps: i })) })
    await page.getByRole("combobox", { name: "Sort by" }).selectOption("Download")
    await option(page, /^Client 30/).click()
    const list = page.locator("[data-split] > div").first()
    const before = await list.evaluate((it) => it.scrollTop)
    expect(before).toBeGreaterThan(0)
    // Values change, and no client changes its place.
    await emit(page, recordedSnapshot({ clients: many(60, (i) => ({ down_kbps: i + 1000 })), pulled_at_unix: PULLED_AT + 5 }))
    await expect(option(page, /^Client 30/)).toHaveAttribute("aria-selected", "true")
    await expect(option(page, /^Client 30/)).toBeFocused()
    expect(await list.evaluate((it) => it.scrollTop)).toBe(before)
    // The order turns round. The focus stays with the client.
    await emit(page, recordedSnapshot({ clients: many(60, (i) => ({ down_kbps: 1000 - i })), pulled_at_unix: PULLED_AT + 9 }))
    await expect(option(page, /^Client 30/)).toBeFocused()
    await expect(details(page).getByRole("heading").first()).toHaveText("Client 30")
  })

  test("a client that was filtered out comes back with its new values", async ({ page }) => {
    await openClients(page, { clients: many(3, () => ({ down_kbps: 1000 })) })
    await search(page).fill("client 1")
    await expect(rows(page)).toHaveCount(1)
    await emit(page, recordedSnapshot({ clients: many(3, () => ({ down_kbps: 7000 })), pulled_at_unix: PULLED_AT + 5 }))
    await search(page).fill("nothing like this")
    await expect(rows(page)).toHaveCount(0)
    await expect(group(page, /^Online/)).toHaveCount(0)
    await search(page).fill("")
    await expect(rows(page)).toContainText(["7.0 Mbps", "7.0 Mbps", "7.0 Mbps"])
  })

  test("keeps the detail of a client that is gone", async ({ page }) => {
    await openClients(page)
    await option(page, /Workstation ETH/).click()
    await emit(page, recordedSnapshot({ clients: [client({ mac: "1", name: "Phone" })], pulled_at_unix: PULLED_AT + 5 }))
    await expect(details(page).getByRole("heading").first()).toHaveText("Workstation ETH")
    await expect(details(page)).toContainText("No longer reported by the Deco")
    await expect(option(page, /Workstation ETH/)).toHaveCount(0)
  })

  test("marks paused, offline and priority clients", async ({ page }) => {
    await openClients(page)
    await expect(option(page, /Studio Tablet/)).toContainText("Priority")
    await group(page, /^Offline/).click()
    const plug = option(page, /Smart Plug/)
    await expect(plug).toContainText("Paused")
    await expect(plug).toContainText("Offline")
    await expect(plug).not.toContainText("bps")
    await plug.click()
    await expect(details(page)).toContainText("Paused")
    await expect(details(page).getByText("- -", { exact: true })).toHaveCount(2)
    await group(page, /^Blocked/).click()
    const blocked = page.getByRole("list", { name: "Blocked clients" })
    await expect(blocked).toContainText("Unknown Phone")
    await expect(blocked).toContainText("DE-AD-BE-EF-00-11")
    await expect(blocked.getByRole("button")).toHaveCount(0)
  })

  test("goes to the Deco of a client", async ({ page }) => {
    await openClients(page)
    await details(page).getByRole("button", { name: "Study" }).click()
    await expect(title(page)).toHaveText("Deco units")
    await expect(title(page)).toBeFocused()
    await expect(details(page).getByRole("heading").first()).toHaveText("Study")
  })

  test("shows only the clients of the Deco it was opened for", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^Study/).click()
    await page.getByRole("button", { name: "Show clients" }).click()
    await expect(title(page)).toHaveText("Clients")
    await expect(page.getByRole("combobox", { name: "Filter by Deco unit" })).toHaveValue(/02$/)
    expect(await names(page)).toEqual(["Studio Tablet"])
  })

  test("tells not reported, none and no match apart", async ({ page }) => {
    await openClients(page, { clients: [], clients_reported: false, blocked_clients: [], blocked_clients_reported: false })
    await expect(main(page)).toContainText("Not reported")
    await expect(search(page)).toHaveCount(0)
    await emit(page, recordedSnapshot({ clients: [], blocked_clients: [] }))
    await expect(main(page)).toContainText("No clients reported by the unit.")
    await emit(page, recordedSnapshot({ blocked_clients: [], blocked_clients_reported: false }))
    await expect(main(page)).toContainText("Blocked: Not reported")
    await search(page).fill("nothing like this")
    await expect(main(page)).toContainText("No matching clients")
  })

  test("cuts a long name in the list and wraps it in the detail", async ({ page }) => {
    const name = "W".repeat(64)
    await openClients(page, { clients: [client({ mac: "1", name })] })
    const inRow = rows(page).locator("bdi").first()
    expect(await inRow.evaluate((it) => it.scrollWidth > it.clientWidth)).toBe(true)
    const heading = details(page).getByRole("heading").first().locator("bdi")
    expect(await heading.evaluate((it) => it.scrollWidth <= it.clientWidth && it.clientHeight > 28)).toBe(true)
  })

  test("finds one of 200 clients within 100 ms", async ({ page, browserName }) => {
    test.skip(browserName !== "chromium", "One engine is enough for a time limit.")
    await openClients(page, { clients: many(200) })
    await expect(rows(page)).toHaveCount(200)
    // Until the page has its new layout. The clock of the page stands still, so the time is taken out here.
    const type = async (text: string, found: number) => {
      const from = performance.now()
      const shown = await search(page).evaluate(async (input: HTMLInputElement, value) => {
        input.value = value
        input.dispatchEvent(new InputEvent("input", { bubbles: true }))
        await Promise.resolve()
        document.body.getBoundingClientRect()
        return document.querySelectorAll("[role=listbox] [role=option]").length
      }, text)
      const ms = performance.now() - from
      expect(shown).toBe(found)
      return ms
    }
    // Other tests run at the same time and only ever add to it: the quickest of five rounds comes closest.
    const best = [Infinity, Infinity, Infinity]
    for (let round = 0; round < 5; round++) {
      for (const [step, [text, found]] of ([["client 1", 111], ["client 19", 11], ["", 200]] as const).entries()) {
        best[step] = Math.min(best[step], await type(text, found))
      }
    }
    expect(Math.max(...best)).toBeLessThan(100)
  })
})

test.describe("on a phone", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true })

  const tab = (page: Page) => nav(page).getByRole("button", { name: /^Clients/ })
  const row = (page: Page, name: RegExp) => main(page).getByRole("button", { name })

  test("the list leads to the detail and back to the same place", async ({ page }) => {
    await connected(page, { clients: many(40) })
    await tab(page).click()
    const content = page.locator("#content")
    await row(page, /^Client 30\b/).scrollIntoViewIfNeeded()
    await search(page).evaluate((it) => (it as HTMLInputElement).blur())
    const scroll = await content.evaluate((it) => it.scrollTop)
    expect(scroll).toBeGreaterThan(0)
    await row(page, /^Client 30\b/).click()
    await expect(title(page)).toHaveText("Client 30")
    await expect(title(page)).toBeFocused()
    await expect(search(page)).toHaveCount(0)
    await page.getByRole("button", { name: /^Back/ }).click()
    await expect(title(page)).toHaveText("Clients")
    await expect(row(page, /^Client 30\b/)).toBeFocused()
    expect(Math.abs((await content.evaluate((it) => it.scrollTop)) - scroll)).toBeLessThan(2)
  })

  test("keeps the search and the open client when the phone turns", async ({ page }) => {
    await connected(page)
    await tab(page).click()
    await search(page).fill("tablet")
    await page.setViewportSize({ width: 844, height: 390 })
    await expect(search(page)).toHaveValue("tablet")
    await row(page, /^Studio Tablet/).click()
    await page.setViewportSize({ width: 390, height: 844 })
    await expect(title(page)).toHaveText("Studio Tablet")
  })

  test("is large enough for a finger and never scrolls sideways", async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 640 })
    await connected(page, { clients: [client({ mac: "1", name: "W".repeat(64), internet_paused: true })] })
    await tab(page).click()
    expect(await smallTargets(page)).toEqual([])
    expect(await search(page).evaluate((it) => getComputedStyle(it).fontSize)).toBe("16px")
    const sideways = () => page.locator("#content").evaluate((it) => it.scrollWidth - it.clientWidth)
    expect(await sideways()).toBe(0)
    await row(page, /^W/).click()
    expect(await smallTargets(page)).toEqual([])
    expect(await sideways()).toBe(0)
  })
})

for (const appearance of ["light", "dark"]) {
  for (const [name, size] of [["computer", [960, 640]], ["phone", [390, 844]]] as const) {
    test(`is accessible on a ${name} in ${appearance}`, async ({ page }) => {
      await page.setViewportSize({ width: size[0], height: size[1] })
      await connected(page, { units: [unit({ mac: "u1", main: true }), unit({ mac: "u2" })] }, { appearance })
      await nav(page).getByRole("button", { name: /^Clients/ }).click()
      await group(page, /^Offline/).click()
      await group(page, /^Blocked/).click()
      await expectAccessible(page)
      await search(page).fill("nothing like this")
      await expectAccessible(page)
    })
  }
}
