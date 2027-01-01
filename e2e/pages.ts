import type { Page } from "@playwright/test"
import { client, expect, recordedSnapshot, settled, unit } from "./fixtures.ts"
import type { UiClient } from "../src/bindings/UiClient.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"

export const nav = (page: Page) => page.getByRole("navigation", { name: "Main" })
export const main = (page: Page) => page.getByRole("main")
export const title = (page: Page) => main(page).getByRole("heading", { level: 1 })
export const panel = (page: Page) => page.getByRole("complementary")
export const status = (page: Page) => page.getByTestId("connection-status")

export const PAGES = ["Network", "Devices", "Settings", "Messages"] as const

/** Opens a page from the menu, at the top or at the bottom of the window. */
export async function show(page: Page, name: (typeof PAGES)[number]): Promise<void> {
  const item = nav(page).getByRole("button", { name: new RegExp(`^${name}`) })
  await item.click()
  await expect(item).toHaveAttribute("aria-current", "page")
}

/** How far anything reaches out of the window or the content sideways. Poll it: after a change the flow takes a moment to fit. */
export const sideways = (page: Page) =>
  page.evaluate(() => {
    const content = document.getElementById("content")!
    return Math.max(content.scrollWidth - content.clientWidth, document.documentElement.scrollWidth - innerWidth)
  })

/**
 * The controls that do not take a press on 48 x 48 px, measured by pressing around them and not by their box.
 * What is covered or scrolled away does not count.
 */
export async function smallTargets(page: Page): Promise<string[]> {
  await settled(page)
  return page.evaluate(() => {
    const found: string[] = []
    const controls = "button, a[href], input, select, [role=switch], [role=radio], [role=menuitemcheckbox], [role=menuitemradio], [role=option]"
    for (const it of document.querySelectorAll<HTMLElement>(controls)) {
      const box = it.getBoundingClientRect()
      const [x, y] = [box.left + box.width / 2, box.top + box.height / 2]
      const hits = (px: number, py: number) => {
        const top = document.elementFromPoint(px, py)
        return top !== null && (it.contains(top) || (top instanceof HTMLLabelElement && top.control === it))
      }
      if (box.width === 0 || !hits(x, y)) continue
      const reach = (dx: number, dy: number) => {
        let way = 0
        while (way < 400 && hits(x + dx * (way + 1), y + dy * (way + 1))) way++
        return way
      }
      const across = reach(-1, 0) + reach(1, 0) + 1
      const down = reach(0, -1) + reach(0, 1) + 1
      // A control that the edge of the page cuts is measured when it has been scrolled into view.
      const content = it.closest("main, aside")?.getBoundingClientRect()
      if (content && (box.bottom > content.bottom - 24 || box.top < content.top)) continue
      if (across < 47 || down < 47) found.push(`${it.getAttribute("aria-label") ?? it.textContent}: takes ${across}x${down}`)
    }
    return found
  })
}

const KINDS = ["phone", "laptop", "tv", "iot", "tablet", "game", "printer"]
const LINKS = ["band5", "band2_4", "band6", "wired", "mlo"]
const mac = (n: number) => `02:00:00:00:${(n >> 8).toString(16).padStart(2, "0")}:${(n & 255).toString(16).padStart(2, "0")}`.toUpperCase()

/** A home of any size. Every second device is busy, every seventh is offline. Decos hang two by two on the ones before. */
export function bigHome(decos: number, devices: number, changes: Partial<UiSnapshot> = {}): UiSnapshot {
  const units = Array.from({ length: decos }, (_, i) =>
    unit({
      mac: mac(0xff00 + i),
      main: i === 0,
      parent_mac: i === 0 ? "" : mac(0xff00 + ((i - 1) >> 1)),
      nickname: i === 0 ? "Main Hall" : `Deco ${i + 1}`,
      ip: `192.168.68.${i + 1}`,
      down_kbps: 40_000 - i * 1000,
      up_kbps: 4000 - i * 100,
    }),
  )
  const clients: UiClient[] = Array.from({ length: devices }, (_, i) =>
    client({
      mac: mac(i + 1),
      name: `Device ${i + 1}`,
      ip: `192.168.69.${i + 1}`,
      kind: KINDS[i % KINDS.length],
      interface: LINKS[i % LINKS.length],
      unit_mac: units[i % decos].mac,
      online: i % 7 !== 6,
      down_kbps: i % 2 === 0 ? (devices - i) * 150 : 0,
      up_kbps: i % 2 === 0 ? (devices - i) * 11 : 0,
    }),
  )
  return recordedSnapshot({ units, clients, ...changes })
}
