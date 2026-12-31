import { expect, type Page, test } from "@playwright/test"
import type { LightState } from "../src/bindings/LightState.ts"
import { calls, connected, emit, expectAccessible, light, recordedSnapshot, sent } from "./fixtures.ts"
import { main, show } from "./pages.ts"

/** Opens the screen with this state of the light. */
async function open(page: Page, state: LightState | null, refuse?: Record<string, string>) {
  await connected(page, {}, { answers: { light_state: state }, refuse })
  await show(page, "Deco units")
}

const become = (page: Page, state: LightState) =>
  page.evaluate((it) => {
    window.__ANSWERS__.light_state = it
  }, state)

const nightMode = (page: Page) => page.getByRole("switch", { name: "Night mode of the unit LEDs" })
const row = (page: Page) => main(page).locator("dl > div", { hasText: "Unit LEDs" })

const DONE = { since_ms: 5, stage: "done", text: "Done. The Deco shows the new setting.", before: "", wanted: "" } as const

test("one press on the switch sends one change, and the undo is the same switch", async ({ page }) => {
  await open(page, light())
  await expect(nightMode(page)).toBeChecked()
  await expect(row(page)).toContainText("On · Night mode 22:00–07:00")
  await expectAccessible(page)
  const height = (await row(page).boundingBox())?.height
  expect(await calls(page, "set_night_mode")).toBe(0)

  await become(page, light({ night_mode: false, change: DONE }))
  await nightMode(page).click()
  await expect(nightMode(page)).not.toBeChecked()
  expect(await sent(page, "set_night_mode")).toEqual([{ on: false, seen: light().reply }])
  // The switch shows the result. The text is for a screen reader only.
  await expect(row(page).getByRole("status")).toHaveText(DONE.text)
  expect((await row(page).boundingBox())?.height).toBe(height)
  await expectAccessible(page)

  await become(page, light({ change: DONE }))
  await nightMode(page).press("Space")
  await expect(nightMode(page)).toBeChecked()
  expect(await calls(page, "set_night_mode")).toBe(2)
})

test("shows where the switch was put while it saves, and takes no second press", async ({ page }) => {
  await open(page, light())
  await expect(nightMode(page)).toBeChecked()
  await page.evaluate(() => {
    window.__ANSWERS__.set_night_mode = new Promise((done) => Object.assign(window, { finish: () => done(null) }))
  })
  await nightMode(page).click()
  await expect(row(page)).toContainText("Saving…")
  await expect(nightMode(page)).not.toBeChecked()
  await expect(nightMode(page)).toBeFocused()
  await expect(nightMode(page)).toBeDisabled()
  await nightMode(page).click({ force: true })
  await nightMode(page).press("Space")
  expect(await calls(page, "set_night_mode")).toBe(1)

  // The Deco kept the old setting, so the switch goes back.
  await page.evaluate(() => (window as unknown as { finish: () => void }).finish())
  await expect(row(page)).not.toContainText("Saving…")
  await expect(nightMode(page)).toBeChecked()
})

test("blocks after an unclear result until the user has checked it", async ({ page }) => {
  const unclear = {
    since_ms: 1_800_000_000_123,
    stage: "unclear",
    text: "The Deco still has the old setting.",
    before: "{}",
    wanted: "{}",
  } as const
  await open(page, light({ change: unclear }))
  await expect(page.getByText(unclear.text)).toBeVisible()
  await expect(nightMode(page)).toBeDisabled()
  await expect(page.getByRole("region", { name: "Before the change" })).toBeVisible()
  await expectAccessible(page)
  await become(page, light())
  await page.getByRole("button", { name: "I have checked the light" }).click()
  expect(await sent(page, "clear_change")).toEqual([{ sinceMs: unclear.since_ms }])
  await expect(nightMode(page)).toBeEnabled()
})

test("says why nothing was sent, and the switch goes back", async ({ page }) => {
  const why = "The setting has changed in the meantime. Nothing was sent."
  await open(page, light(), { set_night_mode: why })
  await nightMode(page).click()
  await expect(page.getByText(why)).toBeVisible()
  await expect(nightMode(page)).toBeChecked()
  expect(await calls(page, "set_night_mode")).toBe(1)
})

test("is a plain row when the light cannot be changed, and waits for a result", async ({ page }) => {
  const refusal = "The status light is off."
  await open(page, light({ night_mode: null, refusal }))
  await expect(page.getByText(refusal)).toBeVisible()
  await expect(nightMode(page)).toHaveCount(0)

  const checking = { since_ms: 5, stage: "checking", text: "The change was sent.", before: "", wanted: "" } as const
  await become(page, light({ change: checking }))
  await emit(page, recordedSnapshot())
  await expect(page.getByText(checking.text)).toBeVisible()
  await expect(nightMode(page)).toBeDisabled()
})

test("has no switch before the light was read", async ({ page }) => {
  await open(page, light({ reply: null, night_mode: null }))
  await expect(row(page)).toBeVisible()
  await expect(nightMode(page)).toHaveCount(0)
})

test.describe("with touch", () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 568 } })

  test("is large enough for a finger on the smallest phone", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await main(page).getByRole("button", { name: /^All Decos/ }).click()
    const box = await nightMode(page).boundingBox()
    expect(box?.width).toBeGreaterThanOrEqual(48)
    expect(box?.height).toBeGreaterThanOrEqual(48)
    expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(320)
  })
})
