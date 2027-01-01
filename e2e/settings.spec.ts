import type { Page } from "@playwright/test"
import type { Setting } from "../src/bindings/Setting.ts"
import type { SettingChange } from "../src/bindings/SettingChange.ts"
import type { SettingState } from "../src/bindings/SettingState.ts"
import type { SettingsState } from "../src/bindings/SettingsState.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { away, calls, connected, emit, expect, expectAccessible, LOGIN, open, PULLED_AT, recordedSnapshot, sent, settings, signedOut, test } from "./fixtures.ts"
import { main, nav, show, sideways, smallTargets, title } from "./pages.ts"

/** The settings with this state of the night mode. */
const light = (changes: Partial<SettingState> = {}, change: SettingChange | null = null) =>
  settings({ night_mode: changes }, change)

/** Opens Settings with this state of the settings. */
async function openSettings(page: Page, state = settings(), refuse?: Record<string, string>, changes: Partial<UiSnapshot> = {}) {
  await connected(page, changes, { answers: { setting_state: state }, refuse })
  await show(page, "Settings")
}

const become = (page: Page, state: SettingsState) =>
  page.evaluate((it) => {
    window.__ANSWERS__.setting_state = it
  }, state)

const row = (page: Page, id: string) => main(page).locator(`[data-row="${id}"]`)
const control = (page: Page, name: string) => page.getByRole("switch", { name, exact: true })
const nightMode = (page: Page) => control(page, "Night mode for the lights")
const clear = (page: Page) => main(page).getByRole("button", { name: "I have checked it" })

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

/** Lets a command wait for its answer. The function gives it. */
async function hold(page: Page, command: string, answer: unknown = null) {
  const name = `answer_${command}_${await calls(page, command)}`
  await page.evaluate(
    ([cmd, key, value]) => {
      window.__ANSWERS__[cmd as string] = new Promise((done) => Object.assign(window, { [key as string]: () => done(value) }))
    },
    [command, name, answer] as const,
  )
  return () => page.evaluate((key) => (window as unknown as Record<string, () => void>)[key](), name)
}

test.describe("changes", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("one press on the switch sends one change, and the undo is the same switch", async ({ page }) => {
    await openSettings(page, light())
    await expect(nightMode(page)).toBeChecked()
    await expect(row(page, "night_mode")).toContainText("On · Night mode 22:00–07:00")
    await expectAccessible(page)
    expect(await calls(page, "change_setting")).toBe(0)

    await become(page, light({ on: false }, DONE))
    await nightMode(page).click()
    await expect(nightMode(page)).not.toBeChecked()
    expect(await sent(page, "change_setting")).toEqual([{ setting: "night_mode", on: false, seen: light().settings[0].reply }])
    // In place of the hours.
    await expect(row(page, "night_mode").locator("small")).toHaveText("Off, confirmed by the Deco")
    await expectAccessible(page)

    await become(page, light({}, { ...DONE, on: true }))
    await nightMode(page).press("Space")
    await expect(nightMode(page)).toBeChecked()
    await expect(row(page, "night_mode").locator("small")).toHaveText("On, confirmed by the Deco")
    expect(await calls(page, "change_setting")).toBe(2)
  })

  test("the switch moves only when the Deco reports the new value, and takes no second press", async ({ page }) => {
    await openSettings(page, light())
    await expect(nightMode(page)).toBeChecked()
    const finish = await hold(page, "change_setting")
    await nightMode(page).click()
    await expect(row(page, "night_mode").locator("small")).toHaveText("Sending…")
    await expect(nightMode(page)).toBeChecked()
    await expect(nightMode(page)).toBeFocused()
    await expect(nightMode(page)).toBeDisabled()
    await nightMode(page).click({ force: true })
    await nightMode(page).press("Space")
    // No other switch takes a press either, and none asks.
    await control(page, "UPnP").click({ force: true })
    await control(page, "Beamforming").click({ force: true })
    await expect(main(page).getByRole("group")).toHaveCount(0)
    expect(await calls(page, "change_setting")).toBe(1)

    await become(page, light({}, CHECKING))
    await finish()
    await expect(row(page, "night_mode").locator("small")).toHaveText("Checking…")
    await expect(nightMode(page)).toBeChecked()

    await become(page, light({ on: false }, DONE))
    await emit(page, recordedSnapshot())
    await expect(row(page, "night_mode").locator("small")).toHaveText("Off, confirmed by the Deco")
    await expect(nightMode(page)).not.toBeChecked()
    await expect(nightMode(page)).toBeEnabled()
    expect(await calls(page, "change_setting")).toBe(1)
  })

  test("the switch stays where it is when the Deco kept the old setting", async ({ page }) => {
    await openSettings(page, light())
    const finish = await hold(page, "change_setting")
    await nightMode(page).click()
    await expect(row(page, "night_mode")).toContainText("Sending…")
    await finish()
    await expect(row(page, "night_mode")).not.toContainText("Sending…")
    await expect(row(page, "night_mode")).not.toContainText("confirmed")
    await expect(nightMode(page)).toBeChecked()
  })

  test("blocks after an unclear result until the user has checked it", async ({ page }) => {
    await openSettings(page, light({}, UNCLEAR))
    await expect(page.getByText(UNCLEAR.text)).toBeVisible()
    await expect(nightMode(page)).toBeDisabled()
    await nightMode(page).click({ force: true })
    await expect(page.getByRole("region", { name: "Before the change" })).toBeVisible()
    await expectAccessible(page)
    await become(page, light())
    await clear(page).click()
    expect(await sent(page, "clear_change")).toEqual([{ sinceMs: UNCLEAR.since_ms }])
    expect(await calls(page, "change_setting")).toBe(0)
    await expect(nightMode(page)).toBeEnabled()
  })

  test("keeps the button when clearing fails", async ({ page }) => {
    const why = "Deco could not save its note."
    await openSettings(page, light({}, UNCLEAR), { clear_change: why })
    await clear(page).click()
    await expect(page.getByText(why)).toBeVisible()
    await expect(clear(page)).toBeVisible()
  })

  test("says why nothing was sent, and the switch has not moved", async ({ page }) => {
    const why = "The setting has changed in the meantime. Nothing was sent."
    await openSettings(page, light(), { change_setting: why })
    await nightMode(page).click()
    await expect(row(page, "night_mode").getByText(why)).toBeVisible()
    await expect(nightMode(page)).toBeChecked()
    await expect(nightMode(page)).toBeEnabled()
    expect(await calls(page, "change_setting")).toBe(1)
  })

  test("shows a change that the Deco refused, and takes the next press", async ({ page }) => {
    const refused: SettingChange = { ...DONE, stage: "refused", text: "The Deco refused the change (error 1). It has the old setting." }
    await openSettings(page, light())
    await become(page, light({}, refused))
    await nightMode(page).click()
    await expect(row(page, "night_mode").getByText(refused.text)).toBeVisible()
    await expect(nightMode(page)).toBeChecked()
    await expect(nightMode(page)).toBeEnabled()
    await expect(clear(page)).toHaveCount(0)
  })

  test("is a plain row when the light cannot be changed, and waits for a result", async ({ page }) => {
    const refusal = "The status light is off."
    await openSettings(page, light({ on: null, refusal }))
    await expect(page.getByText(refusal)).toBeVisible()
    await expect(nightMode(page)).toHaveCount(0)

    await become(page, light({}, CHECKING))
    await emit(page, recordedSnapshot())
    await expect(page.getByText(CHECKING.text)).toBeVisible()
    await expect(row(page, "night_mode").locator("small")).toHaveText("Checking…")
    await expect(nightMode(page)).toBeDisabled()
    await expect(nightMode(page)).toBeChecked()

    await become(page, light({ on: false }, DONE))
    await emit(page, recordedSnapshot())
    await expect(row(page, "night_mode").locator("small")).toHaveText("Off, confirmed by the Deco")
    await expect(nightMode(page)).toBeEnabled()
  })

  test("has no switch before the setting was read", async ({ page }) => {
    const unread = Object.fromEntries(settings().settings.map((it) => [it.setting, { reply: null, on: null }]))
    await openSettings(page, settings(unread))
    await expect(row(page, "night_mode")).toContainText("On · Night mode 22:00–07:00")
    await expect(row(page, "upnp")).toBeVisible()
    await expect(page.getByRole("switch")).toHaveCount(0)
  })

  for (const { name, setting, on } of [
    { name: "Client isolation", setting: "client_isolation", on: true },
    { name: "UPnP", setting: "upnp", on: false },
    { name: "SIP helper", setting: "sip_alg", on: false },
  ] as const) {
    test(`${name} changes with one press`, async ({ page }) => {
      await openSettings(page)
      await expect(control(page, name)).toBeChecked({ checked: !on })
      await become(page, settings({ [setting]: { on, refusal: null } }, { ...DONE, setting, on }))
      await control(page, name).click()
      await expect(control(page, name)).toBeChecked({ checked: on })
      const seen = `{\n  "enable": ${!on}\n}`
      expect(await sent(page, "change_setting")).toEqual([{ setting, on, seen }])
      await expectAccessible(page)
    })
  }

  for (const { name, setting } of [
    { name: "Fast roaming", setting: "fast_roaming" },
    { name: "Beamforming", setting: "beamforming" },
  ] as const) {
    test(`${name} asks first, because Wi-Fi drops`, async ({ page }) => {
      await openSettings(page)
      const question = main(page).getByRole("group", { name: /^Wi-Fi drops for a short time/ })
      const keep = question.getByRole("button", { name: "Keep it on" })
      const turnOff = question.getByRole("button", { name: `Turn off ${name.toLowerCase()}` })
      await control(page, name).click()
      await expect(question).toContainText("They connect again by themselves.")
      await expect(keep).toBeFocused()
      await expectAccessible(page)
      for (const leave of [() => keep.click(), () => page.keyboard.press("Escape")]) {
        await leave()
        await expect(question).toBeHidden()
        await expect(control(page, name)).toBeChecked()
        await expect(control(page, name)).toBeFocused()
        expect(await calls(page, "change_setting")).toBe(0)
        await control(page, name).click()
        await expect(keep).toBeFocused()
      }

      await become(page, settings({ [setting]: { on: false } }, { ...DONE, setting }))
      await turnOff.click()
      await expect(control(page, name)).not.toBeChecked()
      await expect(control(page, name)).toBeFocused()
      const seen = '{\n  "enable": true\n}'
      expect(await sent(page, "change_setting")).toEqual([{ setting, on: false, seen }])
      await control(page, name).click()
      await expect(question.getByRole("button", { name: `Turn on ${name.toLowerCase()}` })).toBeVisible()
      await expect(question.getByRole("button", { name: "Keep it off" })).toBeFocused()
    })
  }

  test("an open question sends nothing once another change waits for its result", async ({ page }) => {
    await openSettings(page)
    await control(page, "Beamforming").click()
    await become(page, settings({}, { ...UNCLEAR, setting: "upnp" }))
    await emit(page, recordedSnapshot())
    await expect(clear(page)).toBeVisible()
    await page.getByRole("button", { name: "Turn off beamforming" }).click()
    await expect(main(page).getByRole("group")).toHaveCount(0)
    expect(await calls(page, "change_setting")).toBe(0)
  })

  test("an open question keeps what it asked when the Deco reports another value", async ({ page }) => {
    await openSettings(page)
    await control(page, "Beamforming").click()
    await become(page, settings({ beamforming: { on: false } }))
    await emit(page, recordedSnapshot())
    await expect(control(page, "Beamforming")).not.toBeChecked()
    await page.getByRole("button", { name: "Turn off beamforming" }).click()
    // The Rust side answers that it is set like this already.
    expect(await sent(page, "change_setting")).toMatchObject([{ setting: "beamforming", on: false }])
  })

  test("a change without a clear result holds back every other switch", async ({ page }) => {
    await openSettings(page, settings({}, { ...UNCLEAR, setting: "beamforming" }))
    await expect(clear(page)).toHaveCount(1)
    const all: Setting[] = ["night_mode", "fast_roaming", "client_isolation", "upnp", "sip_alg"]
    for (const id of all) await expect(row(page, id)).toContainText("Waits for the result of the last change: Beamforming.")
    const switches = page.getByRole("switch")
    await expect(switches).toHaveCount(6)
    for (const it of await switches.all()) {
      await expect(it).toBeDisabled()
      await it.click({ force: true })
    }
    expect(await calls(page, "change_setting")).toBe(0)
    await expect(main(page).getByRole("group")).toHaveCount(0)
    await expectAccessible(page)
  })

  test("a refresh in between neither moves the switch nor loses the answer", async ({ page }) => {
    await openSettings(page, light())
    await expect(nightMode(page)).toBeChecked()
    // The page asks after the press. That answer comes late, and the next question gets none yet.
    const answer = await hold(page, "setting_state", light({ on: false }, DONE))
    const questions = await calls(page, "setting_state")
    await nightMode(page).click()
    await expect.poll(() => calls(page, "setting_state")).toBe(questions + 1)
    await hold(page, "setting_state")
    await emit(page, recordedSnapshot())
    await expect.poll(() => calls(page, "setting_state")).toBe(questions + 2)
    await expect(nightMode(page)).toBeChecked()
    await answer()
    await expect(row(page, "night_mode")).toContainText("Off, confirmed by the Deco")
    await expect(nightMode(page)).not.toBeChecked()
  })

  test("has no switch while the data is not live, but a change can be cleared", async ({ page }) => {
    await openSettings(page)
    await expect(page.getByRole("switch")).toHaveCount(6)
    await control(page, "Beamforming").click()
    await expect(main(page).getByRole("group")).toBeVisible()
    await emit(page, away({ state: "paused" }))
    await expect(page.getByRole("switch")).toHaveCount(0)
    await expect(main(page).getByRole("group")).toHaveCount(0)
    await expect(main(page)).toContainText("Resume to change a setting.")
    await expect(row(page, "night_mode")).toContainText("On · Night mode 22:00–07:00")
    await expectAccessible(page)

    await become(page, settings({}, { ...UNCLEAR, setting: "upnp" }))
    await emit(page, away({ state: "unreachable" }))
    await expect(main(page)).toContainText("Settings can be changed again when Deco is connected.")
    await expect(row(page, "upnp")).toContainText(UNCLEAR.text)
    await expect(page.getByRole("switch")).toHaveCount(0)
    await clear(page).click()
    expect(await calls(page, "clear_change")).toBe(1)
  })

  test("takes the switches away when the data gets old, and the question with them", async ({ page }) => {
    await openSettings(page)
    await control(page, "Beamforming").click()
    // As in app.spec.ts: two refreshes without an answer.
    for (const ms of [16_000, 31_000, 45_000]) await page.clock.runFor(ms)
    await expect(main(page)).toContainText("Refresh to change a setting.")
    await expect(page.getByRole("switch")).toHaveCount(0)
    await emit(page, recordedSnapshot({ pulled_at_unix: PULLED_AT + 96 }))
    await expect(page.getByRole("switch")).toHaveCount(6)
    await expect(main(page).getByRole("group")).toHaveCount(0)
    expect(await calls(page, "change_setting")).toBe(0)
  })
})

test.describe("the page", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("has seven sections in order, and no control for any other setting", async ({ page }) => {
    await openSettings(page)
    const sections = ["Wi-Fi", "Internet", "Local network", "Security", "Decos", "This app", "Log"]
    await expect(main(page).getByRole("heading", { level: 2 })).toHaveText(sections)
    await expect(page.getByRole("navigation", { name: "Sections" }).getByRole("button")).toHaveText(sections)
    await expect(page.getByRole("switch")).toHaveCount(6)
    await expect(main(page).getByRole("radio")).toHaveCount(3)
    await expect(main(page).locator("select, input:not([aria-hidden=true]), textarea")).toHaveCount(0)
    await expect(main(page).getByRole("checkbox")).toHaveCount(0)
    await expect(page.locator("body")).not.toContainText(/password/i)
  })

  test("says what was not reported, without an empty value", async ({ page }) => {
    const unread = Object.fromEntries(settings().settings.map((it) => [it.setting, { reply: null, on: null }]))
    await open(page, {
      snapshot: { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT },
      login: LOGIN,
      answers: { setting_state: settings(unread) },
    })
    await show(page, "Settings")
    const values = await main(page).locator("dl .value").allInnerTexts()
    expect(values.length).toBe(48)
    expect(new Set(values)).toEqual(new Set(["Not reported"]))
    await expect(main(page)).not.toContainText(/undefined|null/)
    await expect(main(page).locator("button.row")).toHaveCount(1)
  })

  test("copies the address without the words around it", async ({ page }) => {
    await openSettings(page)
    await page.evaluate(() => {
      navigator.clipboard.writeText = async (text) => void Object.assign(window, { copied: text })
    })
    await expect(main(page).getByRole("button", { name: /^Copy (?!log)/ })).toHaveCount(3)
    for (const [name, address] of [
      ["Address", "203.0.113.42"],
      ["IPv6", "2001:db8::42"],
    ]) {
      await main(page).getByRole("button", { name: `Copy ${name}`, exact: true }).click()
      expect(await page.evaluate(() => (window as unknown as { copied: string }).copied)).toBe(address)
    }
  })

  test("shows text from the router as text", async ({ page }) => {
    const ssid = "<b>Home</b> شبكة"
    await openSettings(page, settings(), undefined, { ssid })
    await expect(row(page, "name").locator("bdi")).toHaveText(ssid)
  })

  test("the list of sections leads to each one and follows the scrolling", async ({ page }) => {
    await openSettings(page)
    const list = page.getByRole("navigation", { name: "Sections" })
    const mark = list.locator("[aria-current=true]")
    await expect(mark).toHaveText("Wi-Fi")
    await expectAccessible(page)
    const top = (await main(page).boundingBox())!.y
    for (const name of ["Security", "Internet", "This app", "Log", "Wi-Fi"]) {
      await list.getByRole("button", { name }).click()
      const heading = main(page).getByRole("heading", { level: 2, name })
      await expect(heading).toBeFocused()
      await expect(mark).toHaveText(name)
      if (["Security", "Internet"].includes(name)) expect((await heading.boundingBox())!.y - top).toBeLessThan(30)
      // The mark stays also after the scrolling has been noticed.
      await page.waitForTimeout(100)
      await expect(mark).toHaveText(name)
    }
    await main(page).evaluate((it) => it.scrollTo(0, document.querySelector<HTMLElement>("#local")!.offsetTop))
    await expect(mark).toHaveText("Local network")
    await main(page).evaluate((it) => it.scrollTo(0, it.scrollHeight))
    await expect(mark).toHaveText("Log")
    await main(page).evaluate((it) => it.scrollTo(0, 0))
    await expect(mark).toHaveText("Wi-Fi")
    await expect(list).toBeInViewport({ ratio: 1 })
    // Only the content scrolls, never the window.
    expect(await page.evaluate(() => document.documentElement.scrollHeight - innerHeight)).toBe(0)
  })

  test("changes the appearance with the arrow keys, and remembers it", async ({ page }) => {
    await openSettings(page)
    const group = main(page).getByRole("radiogroup", { name: "Appearance" })
    await expect(group.getByRole("radio", { name: "System" })).toBeChecked()
    await group.getByRole("radio", { name: "System" }).focus()
    await page.keyboard.press("ArrowRight")
    await page.keyboard.press("ArrowRight")
    await expect(group.getByRole("radio", { name: "Dark" })).toBeChecked()
    await expect(page.locator("html")).toHaveClass("dark")
    expect(await page.evaluate(() => localStorage.getItem("deco-appearance"))).toBe("dark")
    await expectAccessible(page)
  })

  test("opens About Deco and comes back to its row", async ({ page }) => {
    await openSettings(page)
    const about = main(page).getByRole("button", { name: /^About Deco Version \d+\.\d+\.\d+$/ })
    await about.click()
    await expect(title(page)).toHaveText("About Deco")
    await expect(nav(page).locator("[aria-current]")).toHaveText("Settings")
  })
})

test.describe("list pages", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  const LISTS = [
    ["Address leases", ["Name", "IP", "MAC", "Lease"]],
    ["Address reservations", ["Name", "IP", "MAC"]],
    ["Port forwarding", ["Service", "Protocol", "External", "Internal", "Status"]],
    ["Static routes", ["Name", "Network", "Gateway", "Interface", "Status"]],
    ["Parental profiles", ["Name", "State", "Limits"]],
    ["Access control list", ["Name", "Type", "MAC"]],
    ["Blocked devices", ["Name", "Type", "MAC"]],
  ] as const

  test("have a caption and headers, and Back leads to the same place", async ({ page }) => {
    await openSettings(page)
    for (const [name, columns] of LISTS) {
      const opener = main(page).getByRole("button", { name: new RegExp(`^${name} 1, `) })
      await opener.scrollIntoViewIfNeeded()
      const scrolled = await main(page).evaluate((it) => it.scrollTop)
      await opener.click()
      await expect(title(page)).toHaveText(name)
      await expect(title(page)).toBeFocused()
      await expect(main(page)).toContainText("1 entry")
      const table = main(page).getByRole("table", { name })
      await expect(table.getByRole("columnheader")).toHaveText([...columns])
      await expect(table.getByRole("row")).toHaveCount(2)
      await page.getByRole("button", { name: "Back to Settings" }).click()
      await expect(opener).toBeFocused()
      expect(await main(page).evaluate((it) => it.scrollTop)).toBe(scrolled)
    }
  })

  test("are not offered for a list without entries", async ({ page }) => {
    await openSettings(page, settings(), undefined, { port_forwarding: [], static_routes: [], static_routes_reported: false })
    await expect(row(page, "ports")).toHaveText("Port forwardingNone")
    await expect(row(page, "routes")).toHaveText("Static routesNot reported")
    await expect(main(page).getByRole("button", { name: /^(Port forwarding|Static routes)/ })).toHaveCount(0)
  })

  test("follow a refresh, also when the last entry goes", async ({ page }) => {
    await openSettings(page)
    await row(page, "ports").click()
    await expectAccessible(page)
    await emit(page, recordedSnapshot({ port_forwarding: [] }))
    await expect(main(page)).toContainText("None")
    await expect(main(page).getByRole("table")).toHaveCount(0)
  })

  test("scroll a wide table by keyboard, and only the table", async ({ page }) => {
    const [route] = recordedSnapshot().static_routes
    const wide = { ...route, name: "Lab", interface: "a-very-long-interface-name-for-a-bridge-0123456789".repeat(2) }
    for (const [width, height] of [
      [860, 600],
      [390, 844],
    ]) {
      await page.setViewportSize({ width, height })
      await openSettings(page, settings(), undefined, { static_routes: [wide] })
      await row(page, "routes").click()
      const region = main(page).getByRole("region", { name: "Static routes" })
      await expect(region).toHaveAttribute("tabindex", "0")
      await region.focus()
      await page.keyboard.press("ArrowRight")
      await page.clock.runFor(500)
      await expect.poll(() => region.evaluate((it) => it.scrollLeft)).toBeGreaterThan(0)
      await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
    }
  })
})

test.describe("with touch", () => {
  for (const [width, height] of [
    [320, 568],
    [390, 844],
    [844, 390],
    [1024, 768],
  ]) {
    test.describe(`${width}x${height}`, () => {
      test.use({ hasTouch: true, viewport: { width, height } })

      test("is large enough for a finger and never scrolls sideways", async ({ page }) => {
        await openSettings(page, settings({}, { ...UNCLEAR, setting: "beamforming" }))
        const steps = await main(page).evaluate((it) => Math.ceil(it.scrollHeight / (it.clientHeight / 2)))
        for (let step = 0; step < steps; step++) {
          await main(page).evaluate((it, at) => it.scrollTo(0, (at * it.clientHeight) / 2), step)
          expect(await smallTargets(page)).toEqual([])
        }
        await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
        await row(page, "ports").tap()
        expect(await smallTargets(page)).toEqual([])
        await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
        await page.getByRole("button", { name: "Back to Settings" }).tap()
        await expect(row(page, "ports")).toBeFocused()
      })
    })
  }

  test.describe("on a phone", () => {
    test.use({ hasTouch: true, viewport: { width: 390, height: 844 } })

    test("values and words of switches end at 16px on the right, and the sections have no mark", async ({ page }) => {
      await openSettings(page)
      const ends = await main(page)
        .locator("dd.value, [role=switch], button.row, [role=radiogroup]")
        .evaluateAll((all) => all.map((it) => Math.round(it.getBoundingClientRect().right)))
      expect(ends.length).toBeGreaterThan(20)
      expect(new Set(ends)).toEqual(new Set([374]))
      const list = page.getByRole("navigation", { name: "Sections" })
      await expect(list.locator("[aria-current]")).toHaveCount(0)
      await list.getByRole("button", { name: "Decos" }).tap()
      await expect(main(page).getByRole("heading", { name: "Decos" })).toBeFocused()
    })
  })
})
