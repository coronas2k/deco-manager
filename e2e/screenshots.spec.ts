import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { connected, expect, test, unit } from "./fixtures.ts"

type Shot = {
  name: string
  size?: [number, number]
  appearance?: string
  changes?: Partial<UiSnapshot>
  tab?: string
}

const failed = { status: "failed", error: "The Deco did not answer." }
const manyUnits = [
  unit({ mac: "0", main: true, nickname: "Main Hall" }),
  ...Array.from({ length: 9 }, (_, i) => unit({ mac: `${i + 1}`, parent_mac: `${i >> 1}`, nickname: `Deco ${i + 1}` })),
]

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
]

for (const { name, size = [960, 640], appearance = "light", changes, tab } of SHOTS) {
  test(name, async ({ page }) => {
    await page.setViewportSize({ width: size[0], height: size[1] })
    await connected(page, changes, { appearance })
    if (tab) await page.getByRole("navigation").getByRole("button", { name: tab }).click()
    await page.evaluate(() => document.fonts.ready)
    await expect(page).toHaveScreenshot(`${name}.png`)
  })
}
