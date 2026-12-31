import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { connected, expect, PULLED_AT, recordedSnapshot, signedOut, test, unit } from "./fixtures.ts"
import { main, show } from "./pages.ts"

type Shot = {
  name: string
  size?: [number, number]
  appearance?: string
  changes?: Partial<UiSnapshot>
  tab?: string
  screen?: string
  /** The row to choose on that screen. */
  row?: string
  /** The table to scroll to its right end. */
  table?: string
}

const failed = { status: "failed", error: "The Deco did not answer." }
const manyUnits = [
  unit({ mac: "0", main: true, nickname: "Main Hall" }),
  ...Array.from({ length: 9 }, (_, i) => unit({ mac: `${i + 1}`, parent_mac: `${i >> 1}`, nickname: `Deco ${i + 1}` })),
]

const withUpdate = recordedSnapshot().units.map((it) =>
  it.main ? it : { ...it, need_upgrade: true, new_version: "1.3.6 Build 26111812 Rel. 22591" },
)

/** Connected, but the router reported nothing. */
const noAnswer: Partial<UiSnapshot> = { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT }

const SHOTS: Shot[] = [
  { name: "overview-dark", appearance: "dark" },
  { name: "overview-light" },
  { name: "overview-1440-dark", size: [1440, 900], appearance: "dark" },
  { name: "overview-1440-light", size: [1440, 900] },
  { name: "overview-860-light", size: [860, 600] },
  { name: "overview-rail-light", size: [680, 700] },
  { name: "overview-failed-dark", appearance: "dark", changes: failed },
  { name: "overview-stale-light", changes: { pulled_at_unix: 1797705000 - 120 } },
  { name: "overview-many-units-dark", appearance: "dark", changes: { units: manyUnits } },
  { name: "phone-overview-dark", size: [390, 844], appearance: "dark" },
  { name: "phone-overview-light", size: [390, 844] },
  { name: "phone-overview-360-light", size: [360, 640] },
  { name: "phone-more-dark", size: [390, 844], appearance: "dark", tab: "More" },
  { name: "phone-landscape-dark", size: [844, 390], appearance: "dark" },
  { name: "units-all-dark", appearance: "dark", screen: "Deco units" },
  { name: "units-detail-light", screen: "Deco units", row: "Study", changes: { units: withUpdate } },
  { name: "phone-units-light", size: [390, 844], screen: "Deco units", changes: { units: withUpdate } },
  { name: "wifi-dark", appearance: "dark", screen: "Wi-Fi" },
  { name: "internet-dark", size: [960, 1000], appearance: "dark", screen: "Internet" },
  { name: "not-reported-dark", size: [960, 1000], appearance: "dark", screen: "Internet", changes: noAnswer },
  { name: "local-network-dark", size: [960, 900], appearance: "dark", screen: "Local network" },
  {
    name: "phone-local-network-dark",
    size: [390, 844],
    appearance: "dark",
    screen: "Local network",
    table: "Port forwarding",
  },
  { name: "security-dark", size: [960, 900], appearance: "dark", screen: "Security" },
  { name: "messages-dark", appearance: "dark", screen: "Messages" },
  { name: "about-dark", appearance: "dark", screen: "About" },
]

for (const { name, size = [960, 640], appearance = "light", changes, tab, screen, row, table } of SHOTS) {
  test(name, async ({ page }) => {
    await page.setViewportSize({ width: size[0], height: size[1] })
    await connected(page, changes, { appearance })
    if (tab) await page.getByRole("navigation").getByRole("button", { name: tab }).click()
    if (screen) await show(page, screen)
    if (row) await main(page).getByRole("option", { name: row }).click()
    if (table) await main(page).getByRole("region", { name: table }).evaluate((it) => it.scrollBy(it.scrollWidth, 0))
    // No row may look hovered.
    if (screen) await page.mouse.move(0, 0)
    await page.evaluate(() => document.fonts.ready)
    await expect(page).toHaveScreenshot(`${name}.png`)
  })
}
