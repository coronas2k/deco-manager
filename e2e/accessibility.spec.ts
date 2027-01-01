import type { Page } from "@playwright/test"
import { connected, expect, expectAccessible, recordedSnapshot, test } from "./fixtures.ts"
import { bigHome, main, PAGES, show, sideways, smallTargets } from "./pages.ts"

// What a keyboard, large text and wide text spacing need, on every page.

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
  [721, 700],
  [390, 844],
]) {
  test(`every stop of the Tab key can be seen at ${width}`, async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit reaches buttons with Option+Tab")
    test.slow()
    await page.setViewportSize({ width, height })
    await connected(page)
    for (const name of PAGES) {
      await show(page, name)
      await main(page).getByRole("heading", { level: 1 }).focus()
      const seen: string[] = []
      for (let i = 0; i < 120; i++) {
        await page.keyboard.press("Tab")
        const stop = await focused(page)
        if (!stop) break
        expect(stop.problems, `${name}: ${stop.id}`).toEqual([])
        seen.push(stop.id)
      }
      // The focus leaves at the end: no part of the page holds it back.
      if (name !== "Messages") expect(seen.length, name).toBeGreaterThan(0)
      expect(seen.length, name).toBeLessThan(120)
    }
  })
}

test("each page has one title, and headings below it", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 })
  await connected(page)
  for (const name of PAGES) {
    await show(page, name)
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1)
    const all = await main(page).locator("h1, h2, h3, h4").evaluateAll((all) => all.map((it) => Number(it.tagName[1])))
    expect(all[0], name).toBe(1)
    const levels = all.slice(1)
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
  page.locator("body").evaluate((content) =>
    [content, ...content.querySelectorAll("*")]
      .filter((it) => {
        if (it.closest(".sr-only") || it.closest("svg") || it.closest("[role=region]:has(table)")) return false
        const style = getComputedStyle(it)
        const hidden = style.overflowY === "hidden" || style.overflowY === "clip"
        const tall = hidden && it.scrollHeight > it.clientHeight + 1 && it.clientHeight > 0
        const wide = it.getBoundingClientRect().right > innerWidth + 0.5
        // Lines that leave a row lie on the next one.
        const spills = it.matches(".tree-row") && style.overflowY === "visible" && it.scrollHeight > it.clientHeight + 2
        return tall || wide || spills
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
      for (const name of PAGES) {
        await show(page, name)
        expect.soft(await cutOff(page), name).toEqual([])
      }
    })
  }
}

for (const appearance of ["light", "dark"]) {
  test(`has the names, roles and contrast that WCAG asks for, ${appearance}`, async ({ page }) => {
    await page.setViewportSize({ width: 1180, height: 900 })
    await connected(page, {}, { appearance })
    for (const name of PAGES) {
      await show(page, name)
      await expectAccessible(page)
    }
    await show(page, "Network")
    await main(page).getByRole("button", { name: /^Study/ }).click()
    await expectAccessible(page)
  })
}

// Each size with a small home, a full one and as an access point.
const HOMES = { recorded: recordedSnapshot(), big: bigHome(5, 61), "access point": recordedSnapshot({ mode: "AP" }) }

for (const [width, height] of [
  [320, 568],
  [360, 640],
  [390, 844],
  [480, 800],
  [720, 900],
  [721, 900],
  [768, 1024],
  [844, 390],
  [860, 600],
  [960, 640],
  [1120, 720],
  [1280, 800],
  [1440, 900],
  [1920, 1080],
]) {
  test(`nothing reaches out sideways at ${width}x${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height })
    await connected(page)
    for (const [home, snapshot] of Object.entries(HOMES)) {
      await page.evaluate((it) => window.__EMIT__(it), snapshot)
      for (const name of PAGES) {
        await show(page, name)
        await expect.configure({ soft: true }).poll(() => sideways(page), `${name}, ${home}`).toBeLessThanOrEqual(0)
      }
    }
  })
}

for (const [width, height] of [
  [320, 568],
  [390, 844],
  [844, 390],
  [768, 1024],
  [1024, 768],
  [1280, 800],
]) {
  test.describe(() => {
    test.use({ viewport: { width, height }, hasTouch: true, isMobile: true })
    test(`every control takes a finger at ${width}x${height}`, async ({ page, browserName }) => {
      test.skip(browserName === "webkit", "WebKit on Linux has no coarse pointer")
      await connected(page)
      for (const name of PAGES) {
        await show(page, name)
        expect.soft(await smallTargets(page), name).toEqual([])
        await main(page).evaluate((it) => it.scrollTo(0, it.scrollHeight))
        expect.soft(await smallTargets(page), `${name}, end`).toEqual([])
      }
    })
  })
}
