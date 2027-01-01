import { expect, type Page, test } from "@playwright/test"
import { calls, connected, emit, expectAccessible, recordedSnapshot, settings } from "../fixtures.ts"
import { main, show } from "./pages.ts"

/** What a Deco really says in this mode: no addresses, and leftovers of its time as a router. */
const AP = { mode: "AP", wan: "Dynamic IP", gateway: "", dns: "", dhcp_leases: [], reservations: [], port_forwarding: [], static_routes: [] }

const labels = (page: Page) => main(page).locator("dt").allInnerTexts()
const headings = (page: Page) => main(page).getByRole("heading")
const MAIN_ROUTER = "Done by your main router"

test("an access point shows what it does and names what the main router does", async ({ page }) => {
  await connected(page, AP)
  await expect(main(page)).toContainText("Access point")
  await expect(main(page)).toContainText("Your main router does the routing")
  await expect(main(page)).not.toContainText("Internet address")

  await show(page, "Wi-Fi")
  await expect(headings(page)).toHaveText(["Networks", "Bands", "Radio behaviour", MAIN_ROUTER])
  await expect(page.getByRole("switch")).toHaveCount(2)
  await expectAccessible(page)

  await show(page, "Internet")
  await expect(headings(page)).toHaveText(["Connection", "WAN port", "Last speed test", MAIN_ROUTER])
  expect(await labels(page)).toEqual(["Status", "Fixed WAN Port", "Download", "Upload", "Latency", "Score"])
  await emit(page, recordedSnapshot({ ...AP, gateway: "192.168.15.1", dns: "192.168.15.1" }))
  await expect(main(page).locator("dt")).toHaveCount(8)
  expect((await labels(page)).slice(0, 3)).toEqual(["Status", "Gateway", "DNS"])

  await show(page, "Local network")
  await expect(headings(page)).toHaveText(["Access point", MAIN_ROUTER])
  expect(await labels(page)).toEqual(["Deco address"])
  await expect(main(page)).not.toContainText("255.255.252.0")
  await expect(page.getByRole("switch")).toHaveCount(0)
  await expectAccessible(page)

  await show(page, "Security")
  await expect(headings(page)).toHaveText(["Protection", "Access control", "Access control list 1", "Blocked clients 1", MAIN_ROUTER])
  await expect(main(page)).not.toContainText("Parental profiles")

  await show(page, "About")
  await expect(main(page)).not.toContainText("UPnP")
})

test("a router and an unknown mode show everything", async ({ page }) => {
  await connected(page)
  for (const mode of ["Router", ""]) {
    await emit(page, recordedSnapshot({ mode }))
    await show(page, "Local network")
    await expect(main(page)).toContainText("DHCP Pool")
    await expect(page.getByRole("switch")).toHaveCount(2)
    await expect(main(page)).not.toContainText(MAIN_ROUTER)
  }
})

test("an unclear change can be cleared although the mode has changed", async ({ page }) => {
  const change = { setting: "upnp", on: false, since_ms: 7, stage: "unclear", text: "Not clear.", before: "{}", wanted: "{}" } as const
  await connected(page, AP, { answers: { setting_state: settings({ upnp: { on: null } }, change) } })
  await show(page, "Local network")
  expect(await labels(page)).toEqual(["Deco address", "UPnP"])
  await page.evaluate((it) => void (window.__ANSWERS__.setting_state = it), settings({ upnp: { on: null } }))
  await main(page).getByRole("button", { name: "I have checked it" }).click()
  await expect(main(page).locator("dt")).toHaveText(["Deco address"])
  expect(await calls(page, "clear_change")).toBe(1)
})
