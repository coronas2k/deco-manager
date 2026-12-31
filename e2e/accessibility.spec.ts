import type { Page } from "@playwright/test"
import { connected, expect, test } from "./fixtures.ts"
import { main, show, title } from "./pages.ts"

// What a keyboard, large text and wide text spacing need, on every screen.
// Names, roles and contrast are checked next to the tests of each screen.
const SCREENS = [
  "Overview",
  "Clients",
  "Deco units",
  "Wi-Fi",
  "Internet",
  "Local network",
  "Security",
  "Messages",
  "Connection",
  "About",
]

/** The element with the focus, and what is wrong with it. */
const focused = (page: Page) =>
  page.evaluate(() => {
    const it = document.activeElement
    if (!it || it === document.body) return null
    const box = it.getBoundingClientRect()
    const x = Math.min(Math.max(box.left + box.width / 2, 0), innerWidth - 1)
    const y = Math.min(Math.max(box.top + box.height / 2, 0), innerHeight - 1)
    const top = document.elementFromPoint(x, y)
    // The ring of an input can be drawn by the label around it.
    const ringed = [it, it.closest("label")].some((el) => {
      const style = el && getComputedStyle(el)
      return style && style.outlineStyle !== "none" && Number.parseFloat(style.outlineWidth) >= 2
    })
    const problems: string[] = []
    if (!ringed) problems.push("no ring")
    if (!top || !(it.contains(top) || top.contains(it) || it.closest("label")?.contains(top))) problems.push("covered")
    if (box.bottom < 0 || box.top > innerHeight || box.right < 0 || box.left > innerWidth) problems.push("out of sight")
    return { id: it.outerHTML.slice(0, 160), problems }
  })

for (const [width, height] of [
  [960, 640],
  [680, 700],
  [390, 844],
]) {
  test(`every stop of the Tab key can be seen at ${width}`, async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit reaches buttons with Option+Tab")
    test.slow()
    await page.setViewportSize({ width, height })
    await connected(page)
    for (const name of SCREENS) {
      if (!(width === 390 && ["Overview", "Clients"].includes(name))) await show(page, name)
      else await page.getByRole("navigation").getByRole("button", { name }).click()
      await title(page).focus()
      const seen: string[] = []
      for (let i = 0; i < 80; i++) {
        await page.keyboard.press("Tab")
        const stop = await focused(page)
        if (!stop) break
        expect(stop.problems, `${name}: ${stop.id}`).toEqual([])
        seen.push(stop.id)
      }
      // The focus leaves at the end: no part of the screen holds it back.
      expect(seen.length, name).toBeGreaterThan(0)
      expect(seen.length, name).toBeLessThan(80)
    }
  })
}

test("each screen has one title, and headings below it", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 })
  await connected(page)
  for (const name of SCREENS) {
    await show(page, name)
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1)
    const levels = await main(page).locator("h1, h2, h3, h4").evaluateAll((all) => all.map((it) => Number(it.tagName[1])))
    let last = 1
    for (const level of levels) {
      expect(level, name).toBeGreaterThan(1)
      expect(level - last, name).toBeLessThanOrEqual(1)
      last = level
    }
  }
})

/** Text that its own box cuts off, except one line that ends in an ellipsis. */
const cutOff = (page: Page) =>
  main(page).evaluate((content) =>
    [content, ...content.querySelectorAll("*")]
      .filter((it) => {
        if (it.closest(".sr-only") || it.closest("svg") || it.closest("[role=region]:has(table)")) return false
        const style = getComputedStyle(it)
        const hidden = style.overflowY === "hidden" || style.overflowY === "clip"
        const tall = hidden && it.scrollHeight > it.clientHeight + 1 && it.clientHeight > 0
        const wide = it.getBoundingClientRect().right > innerWidth + 0.5
        return tall || wide
      })
      .slice(0, 5)
      .map((it) => it.outerHTML.slice(0, 160)),
  )

// Larger text of a phone changes only the letters. Zoom of a desktop window
// makes the window narrower instead: the widths from 320 pixels test that.
for (const [change, widths, apply] of [
  ["text twice as large", [390], () => document.documentElement.style.setProperty("font-size", "200%")],
  [
    "wide text spacing",
    [390, 960],
    () => {
      const style = document.documentElement.style
      style.setProperty("letter-spacing", "0.12em")
      style.setProperty("word-spacing", "0.16em")
    },
  ],
] as const) {
  for (const width of widths) {
    test(`${change} fits at ${width}`, async ({ page }) => {
      await page.setViewportSize({ width, height: 844 })
      await connected(page)
      await page.evaluate(apply)
      for (const name of SCREENS) {
        if (!(width === 390 && ["Overview", "Clients"].includes(name))) await show(page, name)
        else await page.getByRole("navigation").getByRole("button", { name }).click()
        expect.soft(await cutOff(page), name).toEqual([])
      }
    })
  }
}
