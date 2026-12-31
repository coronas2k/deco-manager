import { expect, type Page, test } from "@playwright/test"
import { readdirSync, readFileSync } from "node:fs"
import type { LightState } from "../src/bindings/LightState.ts"
import { calls, connected, emit, expectAccessible, recordedSnapshot, sent } from "./fixtures.ts"
import { show } from "./pages.ts"

// `npm run test:trial` opens the trial build. Every other run opens the normal one.
const trial = process.env.DECO_DIST === "dist-trial"
const ANSWER = '{\n  "enable": true,\n  "enable_night_mode": true,\n  "time_begin": 1320\n}'

const light = (changes: Partial<LightState> = {}): LightState => ({
  reply: ANSWER,
  night_mode: true,
  refusal: null,
  allowed: false,
  change: null,
  ...changes,
})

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

test.describe("trial build", () => {
  test.skip(!trial, "needs dist-trial")

  test("sends one change after the switch, the button and the question", async ({ page }) => {
    await open(page, light())
    await expect(page.getByRole("region", { name: "The Deco's answer about its light" })).toContainText('"time_begin": 1320')
    await expect(change(page)).toBeDisabled()
    await expectAccessible(page)

    await become(page, light({ allowed: true }))
    await page.getByRole("radiogroup", { name: "Allow changes" }).getByRole("radio", { name: "On" }).check()
    expect(await sent(page, "allow_changes")).toEqual([{ allowed: true }])
    await expect(change(page)).toHaveText("Turn night mode off")

    await change(page).click()
    await page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click()
    expect(await calls(page, "set_night_mode")).toBe(0)

    const done = { since_ms: 5, stage: "done", text: "Done. The Deco shows the new setting.", before: "", wanted: "" } as const
    await change(page).click()
    await become(page, light({ allowed: true, night_mode: false, change: done }))
    await page.getByRole("alertdialog").getByRole("button", { name: "Turn off" }).click()
    await expect(page.getByText(done.text)).toBeVisible()
    expect(await sent(page, "set_night_mode")).toEqual([{ on: false, seen: ANSWER }])
    // The undo is the same button.
    await expect(change(page)).toHaveText("Turn night mode on")
    await expectAccessible(page)
  })

  test("blocks after an unclear result until the user has checked it", async ({ page }) => {
    const unclear = {
      since_ms: 1_800_000_000_123,
      stage: "unclear",
      text: "The Deco still has the old setting.",
      before: ANSWER,
      wanted: "{}",
    } as const
    await open(page, light({ allowed: true, change: unclear }))
    await expect(page.getByText(unclear.text)).toBeVisible()
    await expect(change(page)).toBeDisabled()
    await expect(page.getByRole("region", { name: "Before the change" })).toBeVisible()
    await expectAccessible(page)
    await become(page, light({ allowed: true }))
    await page.getByRole("button", { name: "I have checked the light" }).click()
    expect(await sent(page, "clear_change")).toEqual([{ sinceMs: unclear.since_ms }])
    await expect(change(page)).toBeEnabled()
  })

  test("says why nothing was sent", async ({ page }) => {
    const why = "The setting has changed in the meantime. Nothing was sent."
    await open(page, light({ allowed: true }), { set_night_mode: why })
    await change(page).click()
    await page.getByRole("alertdialog").getByRole("button", { name: "Turn off" }).click()
    await expect(page.getByText(why)).toBeVisible()
    expect(await calls(page, "set_night_mode")).toBe(1)
  })

  test("offers no button when the light cannot be changed, and waits for a result", async ({ page }) => {
    const refusal = "A Deco has a model or firmware that was not checked for changes."
    await open(page, light({ allowed: true, night_mode: null, refusal }))
    await expect(page.getByText(refusal)).toBeVisible()
    await expect(change(page)).toHaveCount(0)

    const checking = { since_ms: 5, stage: "checking", text: "The change was sent.", before: "", wanted: "" } as const
    await become(page, light({ allowed: true, change: checking }))
    await emit(page, recordedSnapshot())
    await expect(page.getByText(checking.text)).toBeVisible()
    await expect(change(page)).toBeDisabled()
  })

  test("does not claim that it only reads", async ({ page }) => {
    await connected(page)
    await show(page, "About")
    await expect(page.getByText("This is a trial build.")).toBeVisible()
    await expect(page.getByText("It cannot change router settings.")).toHaveCount(0)
  })

  test("says when there is no answer yet", async ({ page }) => {
    await open(page, light({ reply: null, night_mode: null }))
    await expect(page.getByText("Not read yet")).toBeVisible()
    await expect(change(page)).toHaveCount(0)
  })
})

test("a normal build has nothing of the trial", () => {
  test.skip(trial, "needs dist")
  const folder = new URL("../dist/assets/", import.meta.url)
  const scripts = readdirSync(folder).filter((name) => name.endsWith(".js"))
  expect(scripts.length).toBeGreaterThan(0)
  for (const name of scripts) {
    const text = readFileSync(new URL(name, folder), "utf8")
    expect(text).not.toMatch(/light_state|allow_changes|set_night_mode|clear_change|Status light trial/)
  }
})
