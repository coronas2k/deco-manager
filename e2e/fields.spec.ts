import type { Page } from "@playwright/test"
import { connected, expect, recordedSnapshot, test } from "./fixtures.ts"
import { main, panel, show } from "./pages.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"

// Every field that the router reports has a place: a text of its own in each, looked for on all pages.

/** No page shows these. Why: docs/specifications/ui/06-accessibility-and-testing.md, UI-401. */
const WITHOUT_PLACE = ["firmware_list", "firmware_reported", "client_filter", "cpu", "mem"]
/** These are not text for the page, but decide what it says. */
const DECIDES = ["connection", "status", "error", "host", "mode", "internet", "pulled_at_unix", "sync_summary", "log", "message_count", "lan"]

const base = recordedSnapshot()
const text = (name: string) => `text of ${name.replaceAll("_", " ")}`

/** The snapshot with a text of its own in every plain field, and what each of them should show. */
function marked(): { snapshot: UiSnapshot; expected: string[] } {
  const snapshot = structuredClone(base) as UiSnapshot & Record<string, unknown>
  const expected: string[] = []
  for (const [name, value] of Object.entries(base)) {
    if (typeof value !== "string" || WITHOUT_PLACE.includes(name) || DECIDES.includes(name) || name === "speedtest_label") continue
    Object.assign(snapshot, { [name]: text(name) })
    expected.push(text(name))
  }
  Object.assign(snapshot, { speed_down: 701_000, speed_up: 702_000, speed_ping: 73, speed_score: 54, qos_down: 705_000, qos_up: 706_000 })
  expected.push("701 Mbps", "702 Mbps", "73 ms", "score 54", "705 Mbps", "706 Mbps")

  const [first] = base.clients
  const [main, satellite] = base.units
  snapshot.units = [
    { ...main, nickname: "Deco one", down_kbps: 801_000, up_kbps: 802_000, cpu: 11, mem: 0.12 },
    {
      ...satellite, parent_mac: main.mac, nickname: "Deco two", model: "Model two", hardware: "Hardware two", firmware: "Firmware two", ip: "10.0.0.2",
      online: true, need_upgrade: true, new_version: "9.9.9", down_kbps: 803_000, up_kbps: 804_000, signal: "2.4 GHz 1 · 5 GHz 2",
    },
  ]
  expected.push("Deco one", "801 Mbps", "802 Mbps", "11%", "12%")
  expected.push("Deco two", "Model two", "Hardware two", "Firmware two", "10.0.0.2", satellite.mac, "9.9.9", "803 Mbps", "804 Mbps", "1 of 3", "2 of 3")
  snapshot.clients = [
    { ...first, name: "Device one", ip: "10.0.0.11", online: true, down_kbps: 805_000, up_kbps: 806_000, internet_paused: true, enable_priority: true, unit_mac: satellite.mac },
  ]
  expected.push("Device one", "10.0.0.11", first.mac, "805 Mbps", "806 Mbps")
  return { snapshot, expected }
}

/** What all pages say together, with every panel and every list page open once. */
async function readAll(page: Page): Promise<string> {
  const seen: string[] = []
  const read = async (part = main(page)) => void seen.push(await part.innerText())
  await show(page, "Network")
  await read()
  for (const name of ["Deco one", "Deco two", "Device one"]) {
    await main(page).getByRole("button", { name: new RegExp(`^${name}`) }).first().click()
    await expect(panel(page)).toContainText(name)
    await read(panel(page))
    await panel(page).getByRole("button", { name: "Close" }).click()
  }
  await show(page, "Devices")
  await read()
  await show(page, "Settings")
  await read()
  for (const name of LISTS) {
    await main(page).getByRole("button", { name: new RegExp(`^${name}`) }).click()
    await expect(main(page).getByRole("heading", { level: 1 })).toHaveText(name)
    await read()
    await main(page).getByRole("button", { name: "Back to Settings" }).click()
  }
  await show(page, "Messages")
  await read()
  return seen.join("\n")
}

const LISTS = [
  "Address leases",
  "Address reservations",
  "Port forwarding",
  "Static routes",
  "Parental profiles",
  "Access control list",
  "Blocked devices",
]

test.use({ viewport: { width: 1440, height: 1000 } })

test("every value of the router is on some page", async ({ page }) => {
  test.slow()
  const { snapshot, expected } = marked()
  await connected(page, snapshot)
  const all = await readAll(page)
  expect(expected.filter((it) => !all.includes(it))).toEqual([])

  // The entries of the lists, as they were recorded.
  const entries: string[] = []
  for (const it of base.dhcp_leases) entries.push(it.name, it.ip, it.mac)
  for (const it of base.reservations) entries.push(it.name, it.ip, it.mac)
  for (const it of base.port_forwarding) entries.push(it.name)
  for (const it of base.static_routes) entries.push(it.name)
  for (const it of [...base.parental_profiles, ...base.access_control_list, ...base.blocked_clients]) entries.push(it.name)
  for (const it of base.wifi_bands) entries.push(it.label, it.channel)
  expect(entries.length).toBeGreaterThan(10)
  expect(entries.filter((it) => it && !all.includes(it))).toEqual([])
  expect(all).not.toMatch(/undefined|null|NaN|\[object/)
})

test("without any value, no place is blank", async ({ page }) => {
  const empty = Object.fromEntries(
    Object.entries(base)
      .filter(([name]) => !DECIDES.includes(name))
      .map(([name, value]) => [name, typeof value === "string" ? "" : typeof value === "boolean" ? false : Array.isArray(value) ? [] : null]),
  )
  await connected(page, { ...empty, mode: "", internet: "unreported", lan: "", message_count: 0 } as Partial<UiSnapshot>)
  for (const name of ["Network", "Devices", "Settings", "Messages"] as const) {
    await show(page, name)
    const content = main(page)
    await expect(content).not.toContainText(/undefined|null|NaN|\[object/)
    const blank = await content.locator("dd, td").evaluateAll((all) => all.filter((it) => !it.textContent?.trim() && !it.querySelector("[role=switch]")).map((it) => it.parentElement?.textContent))
    expect(blank, name).toEqual([])
  }
  await show(page, "Settings")
  await expect(main(page).getByRole("switch")).toHaveCount(6)
})
