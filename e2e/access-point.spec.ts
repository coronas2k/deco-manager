import type { Page } from "@playwright/test"
import { calls, connected, emit, expect, expectAccessible, recordedSnapshot, settings, test } from "./fixtures.ts"
import { main, show } from "./pages.ts"

/** What a Deco really says in this mode: no addresses, and leftovers of its time as a router. */
const AP = { mode: "AP", wan: "Dynamic IP", gateway: "", dns: "", dhcp_leases: [], reservations: [], port_forwarding: [], static_routes: [] }

const rows = (page: Page, section: string) => main(page).locator(`#${section} [data-row] dt, #${section} button.row > span:first-child`)
const headings = (page: Page) => main(page).getByRole("heading", { level: 2 })
const DONE_BY_ROUTER = "Done by your router"

test("an access point shows what it does and names what the router does", async ({ page }) => {
  await connected(page, AP)
  await show(page, "Settings")
  const sections = ["Wi-Fi", "WAN port", "Access point", "Security", "Decos", DONE_BY_ROUTER, "This app", "Log"]
  await expect(headings(page)).toHaveText(sections)
  await expect(page.getByRole("navigation", { name: "Sections" }).getByRole("button")).toHaveText(sections)
  // Fast roaming, Beamforming and the lights.
  await expect(page.getByRole("switch")).toHaveCount(4)
  await expect(rows(page, "internet")).toHaveText([/^Status/, /^Last speed test/, /^Fixed WAN port/])
  await expect(rows(page, "local")).toHaveText(["Network", "Mode", "Deco address"])
  await expect(rows(page, "security")).toHaveText(["Network quality", "Access control", "Access control list", "Blocked devices"])
  await expect(main(page)).not.toContainText("255.255.252.0")
  const router = main(page).locator("#router")
  await expect(router).toContainText("This Deco works as an access point, so these are set in the router it is connected to.")
  await expect(router).toContainText("Parental profiles")
  await expectAccessible(page)

  await emit(page, recordedSnapshot({ ...AP, gateway: "192.168.15.1", dns: "192.168.15.1" }))
  await expect(rows(page, "internet")).toHaveText([/^Status/, "Gateway", "DNS", /^Last speed test/, /^Fixed WAN port/])
})

test("a router and an unknown mode show everything", async ({ page }) => {
  await connected(page)
  await show(page, "Settings")
  for (const mode of ["Router", ""]) {
    await emit(page, recordedSnapshot({ mode }))
    await expect(rows(page, "internet")).toHaveCount(15)
    await expect(rows(page, "local")).toHaveCount(10)
    await expect(page.getByRole("switch")).toHaveCount(7)
    await expect(main(page)).not.toContainText(DONE_BY_ROUTER)
  }
})

test("an unclear change can be cleared although the mode has changed", async ({ page }) => {
  const change = { setting: "upnp", on: false, since_ms: 7, stage: "unclear", text: "Not clear.", before: "{}", wanted: "{}" } as const
  await connected(page, AP, { answers: { setting_state: settings({ upnp: { on: null } }, change) } })
  await show(page, "Settings")
  await expect(rows(page, "local")).toHaveText(["Network", "Mode", "Deco address", "UPnP"])
  await page.evaluate((it) => void (window.__ANSWERS__.setting_state = it), settings({ upnp: { on: null } }))
  await main(page).getByRole("button", { name: "I have checked it" }).click()
  await expect(rows(page, "local")).toHaveText(["Network", "Mode", "Deco address"])
  expect(await calls(page, "clear_change")).toBe(1)
})
