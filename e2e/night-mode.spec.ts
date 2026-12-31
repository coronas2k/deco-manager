import { expect, type Page, test } from "@playwright/test"
import type { LightState } from "../src/bindings/LightState.ts"
import { calls, connected, emit, expectAccessible, light, recordedSnapshot, sent } from "./fixtures.ts"
import { show } from "./pages.ts"

/** Opens the screen with this state of the light. */
async function open(page: Page, state: LightState | null, refuse?: Record<string, string>) {
  await connected(page, {}, { answers: { light_state: state }, refuse })
  await show(page, "Deco units")
}

const become = (page: Page, state: LightState) =>
  page.evaluate((it) => {
    window.__ANSWERS__.light_state = it
  }, state)

const change = (page: Page) => page.getByRole("button", { name: /^Turn night mode/ })

test("one press sends one change, and the undo is the same button", async ({ page }) => {
  await open(page, light())
  await expect(change(page)).toHaveText("Turn night mode off")
  await expectAccessible(page)
  expect(await calls(page, "set_night_mode")).toBe(0)

  const done = { since_ms: 5, stage: "done", text: "Done. The Deco shows the new setting.", before: "", wanted: "" } as const
  await become(page, light({ night_mode: false, change: done }))
  await change(page).click()
  await expect(page.getByText(done.text)).toBeVisible()
  expect(await sent(page, "set_night_mode")).toEqual([{ on: false, seen: light().reply }])
  await expect(change(page)).toHaveText("Turn night mode on")
  await expectAccessible(page)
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
  await expect(change(page)).toBeDisabled()
  await expect(page.getByRole("region", { name: "Before the change" })).toBeVisible()
  await expectAccessible(page)
  await become(page, light())
  await page.getByRole("button", { name: "I have checked the light" }).click()
  expect(await sent(page, "clear_change")).toEqual([{ sinceMs: unclear.since_ms }])
  await expect(change(page)).toBeEnabled()
})

test("says why nothing was sent", async ({ page }) => {
  const why = "The setting has changed in the meantime. Nothing was sent."
  await open(page, light(), { set_night_mode: why })
  await change(page).click()
  await expect(page.getByText(why)).toBeVisible()
  expect(await calls(page, "set_night_mode")).toBe(1)
})

test("offers no button when the light cannot be changed, and waits for a result", async ({ page }) => {
  const refusal = "The status light is off."
  await open(page, light({ night_mode: null, refusal }))
  await expect(page.getByText(refusal)).toBeVisible()
  await expect(change(page)).toHaveCount(0)

  const checking = { since_ms: 5, stage: "checking", text: "The change was sent.", before: "", wanted: "" } as const
  await become(page, light({ change: checking }))
  await emit(page, recordedSnapshot())
  await expect(page.getByText(checking.text)).toBeVisible()
  await expect(change(page)).toBeDisabled()
})

test("shows nothing before the light was read", async ({ page }) => {
  await open(page, light({ reply: null, night_mode: null }))
  await expect(page.getByRole("heading", { name: "All Decos" })).toBeVisible()
  await expect(page.getByRole("heading", { name: "Status light" })).toHaveCount(0)
  await expect(change(page)).toHaveCount(0)
})
