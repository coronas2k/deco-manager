import { expect, type Page, test } from "@playwright/test"
import type { SettingChange } from "../../src/bindings/SettingChange.ts"
import type { SettingState } from "../../src/bindings/SettingState.ts"
import type { SettingsState } from "../../src/bindings/SettingsState.ts"
import { calls, connected, emit, expectAccessible, recordedSnapshot, sent, settings } from "../fixtures.ts"
import { main, show } from "./pages.ts"

/** The settings with this state of the light. */
const light = (changes: Partial<SettingState> = {}, change: SettingChange | null = null) =>
  settings({ night_mode: changes }, change)

/** Opens the screen with this state of the settings. */
async function open(page: Page, state: SettingsState, refuse?: Record<string, string>, screen = "Deco units") {
  await connected(page, {}, { answers: { setting_state: state }, refuse })
  await show(page, screen)
}

const become = (page: Page, state: SettingsState) =>
  page.evaluate((it) => {
    window.__ANSWERS__.setting_state = it
  }, state)

const nightMode = (page: Page) => page.getByRole("switch", { name: "Night mode of the unit LEDs" })
const row = (page: Page) => main(page).locator("dl > div", { hasText: "Unit LEDs" })

const DONE: SettingChange = {
  setting: "night_mode",
  on: false,
  since_ms: 5,
  stage: "done",
  text: "Done. The Deco shows the new setting.",
  before: "",
  wanted: "",
}
const CHECKING: SettingChange = { ...DONE, stage: "checking", text: "The change was sent." }
const UNCLEAR: SettingChange = {
  ...DONE,
  since_ms: 1_800_000_000_123,
  stage: "unclear",
  text: "The Deco still has the old setting.",
  before: "{}",
  wanted: "{}",
}

test("one press on the switch sends one change, and the undo is the same switch", async ({ page }) => {
  await open(page, light())
  await expect(nightMode(page)).toBeChecked()
  await expect(row(page)).toContainText("On · Night mode 22:00–07:00")
  await expectAccessible(page)
  const height = (await row(page).boundingBox())?.height
  expect(await calls(page, "change_setting")).toBe(0)

  await become(page, light({ on: false }, DONE))
  await nightMode(page).click()
  await expect(nightMode(page)).not.toBeChecked()
  expect(await sent(page, "change_setting")).toEqual([{ setting: "night_mode", on: false, seen: light().settings[0].reply }])
  // The switch shows the result. The text is for a screen reader only.
  await expect(row(page).getByRole("status")).toHaveText(DONE.text)
  expect((await row(page).boundingBox())?.height).toBe(height)
  await expectAccessible(page)

  await become(page, light({}, { ...DONE, on: true }))
  await nightMode(page).press("Space")
  await expect(nightMode(page)).toBeChecked()
  expect(await calls(page, "change_setting")).toBe(2)
})

test("shows where the switch was put while it saves, and takes no second press", async ({ page }) => {
  await open(page, light())
  await expect(nightMode(page)).toBeChecked()
  await page.evaluate(() => {
    window.__ANSWERS__.change_setting = new Promise((done) => Object.assign(window, { finish: () => done(null) }))
  })
  await nightMode(page).click()
  await expect(row(page)).toContainText("Saving…")
  await expect(nightMode(page)).not.toBeChecked()
  await expect(nightMode(page)).toBeFocused()
  await expect(nightMode(page)).toBeDisabled()
  await nightMode(page).click({ force: true })
  await nightMode(page).press("Space")
  expect(await calls(page, "change_setting")).toBe(1)

  // The Deco kept the old setting, so the switch goes back.
  await page.evaluate(() => (window as unknown as { finish: () => void }).finish())
  await expect(row(page)).not.toContainText("Saving…")
  await expect(nightMode(page)).toBeChecked()
})

test("blocks after an unclear result until the user has checked it", async ({ page }) => {
  await open(page, light({}, UNCLEAR))
  await expect(page.getByText(UNCLEAR.text)).toBeVisible()
  await expect(nightMode(page)).toBeDisabled()
  await expect(page.getByRole("region", { name: "Before the change" })).toBeVisible()
  await expectAccessible(page)
  await become(page, light())
  await page.getByRole("button", { name: "I have checked it" }).click()
  expect(await sent(page, "clear_change")).toEqual([{ sinceMs: UNCLEAR.since_ms }])
  await expect(nightMode(page)).toBeEnabled()
})

test("says why nothing was sent, and the switch goes back", async ({ page }) => {
  const why = "The setting has changed in the meantime. Nothing was sent."
  await open(page, light(), { change_setting: why })
  await nightMode(page).click()
  await expect(page.getByText(why)).toBeVisible()
  await expect(nightMode(page)).toBeChecked()
  expect(await calls(page, "change_setting")).toBe(1)
})

test("is a plain row when the light cannot be changed, and waits for a result", async ({ page }) => {
  const refusal = "The status light is off."
  await open(page, light({ on: null, refusal }))
  await expect(page.getByText(refusal)).toBeVisible()
  await expect(nightMode(page)).toHaveCount(0)

  await become(page, light({}, CHECKING))
  await emit(page, recordedSnapshot())
  await expect(page.getByText(CHECKING.text)).toBeVisible()
  await expect(row(page)).toContainText("Saving…")
  await expect(nightMode(page)).toBeDisabled()
  await expect(nightMode(page)).not.toBeChecked()

  await become(page, light({ on: false }, DONE))
  await emit(page, recordedSnapshot())
  await expect(row(page).getByRole("status")).toHaveText(DONE.text)
  await expect(nightMode(page)).toBeEnabled()
})

test("has no switch before the light was read", async ({ page }) => {
  await open(page, light({ reply: null, on: null }))
  await expect(row(page)).toBeVisible()
  await expect(nightMode(page)).toHaveCount(0)
})

for (const { screen, name, setting, on } of [
  { screen: "Wi-Fi", name: "Client Isolation", setting: "client_isolation", on: true },
  { screen: "Local network", name: "UPnP", setting: "upnp", on: false },
  { screen: "Local network", name: "SIP ALG", setting: "sip_alg", on: false },
] as const) {
  test(`${name} changes with one press`, async ({ page }) => {
    await open(page, settings(), undefined, screen)
    const control = page.getByRole("switch", { name })
    await expect(control).toBeChecked({ checked: !on })
    await become(page, settings({ [setting]: { on, refusal: null } }, { ...DONE, setting, on }))
    await control.click()
    await expect(control).toBeChecked({ checked: on })
    const seen = `{\n  "enable": ${!on}\n}`
    expect(await sent(page, "change_setting")).toEqual([{ setting, on, seen }])
    await expectAccessible(page)
  })
}

for (const { name, setting } of [
  { name: "Fast Roaming", setting: "fast_roaming" },
  { name: "Beamforming", setting: "beamforming" },
] as const) {
  test(`${name} asks first, because Wi-Fi drops`, async ({ page }) => {
    await open(page, settings(), undefined, "Wi-Fi")
    const control = page.getByRole("switch", { name })
    const question = page.getByRole("alertdialog", { name: `Turn off ${name}?` })
    await control.click()
    await expect(question).toContainText("Wi-Fi drops for a short time")
    await expectAccessible(page)
    await question.getByRole("button", { name: "Cancel" }).click()
    await expect(question).toBeHidden()
    await expect(control).toBeChecked()
    await expect(control).toBeFocused()
    expect(await calls(page, "change_setting")).toBe(0)

    await become(page, settings({ [setting]: { on: false } }, { ...DONE, setting }))
    await control.click()
    await question.getByRole("button", { name: "Turn off" }).click()
    await expect(control).not.toBeChecked()
    const seen = '{\n  "enable": true\n}'
    expect(await sent(page, "change_setting")).toEqual([{ setting, on: false, seen }])
  })
}

test("a change without a clear result holds back every other switch", async ({ page }) => {
  await open(page, settings({}, { ...UNCLEAR, setting: "beamforming" }), undefined, "Wi-Fi")
  await expect(main(page).getByRole("button", { name: "I have checked it" })).toHaveCount(1)
  const why = "Waits for the result of the last change: Beamforming."
  await expect(main(page).getByText(why)).toHaveCount(2)
  for (const name of ["Fast Roaming", "Beamforming", "Client Isolation"]) {
    await expect(page.getByRole("switch", { name })).toBeDisabled()
  }
  await expectAccessible(page)
  await show(page, "Deco units")
  await expect(nightMode(page)).toBeDisabled()
  await expect(row(page)).toContainText(why)
})

test("the switch stays where it was put when a refresh comes in between", async ({ page }) => {
  await open(page, light())
  await expect(nightMode(page)).toBeChecked()
  // The page asks after the press. That answer comes late, and the next question gets none yet.
  await page.evaluate((after) => {
    window.__ANSWERS__.setting_state = new Promise((done) => Object.assign(window, { answer: () => done(after) }))
  }, light({ on: false }, DONE))
  const questions = await calls(page, "setting_state")
  await nightMode(page).click()
  await expect.poll(() => calls(page, "setting_state")).toBe(questions + 1)
  await page.evaluate(() => {
    window.__ANSWERS__.setting_state = new Promise(() => {})
  })
  await emit(page, recordedSnapshot())
  await expect.poll(() => calls(page, "setting_state")).toBe(questions + 2)
  await page.evaluate(() => (window as unknown as { answer: () => void }).answer())
  await expect(row(page)).not.toContainText("Saving…")
  await expect(nightMode(page)).not.toBeChecked()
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
