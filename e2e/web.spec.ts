// The interface in a browser instead of an app. What the other pages show is the same as in the app.
import type { Page } from "@playwright/test"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { away, connected as openApp, expect, expectAccessible, LOGIN, open, recordedSnapshot, signedOut, test } from "./fixtures.ts"
import { main, nav, PAGES, panel, show, sideways, status, title } from "./pages.ts"
import { commands, emitWeb, openWeb, setGone } from "./web.ts"

const connected = (page: Page, changes: Partial<UiSnapshot> = {}) =>
  openWeb(page, { snapshot: recordedSnapshot(changes), login: LOGIN })
const address = (page: Page) => page.getByRole("combobox", { name: "Deco address" })
const password = (page: Page) => page.getByLabel("Account password", { exact: true })

/** Text and controls, without the shortcuts: those are a known difference. */
const seen = async (page: Page) => ({
  text: (await page.locator("body").innerText()).replace(/(Ctrl |⌘)\w/g, "").replace(/\s+/g, " "),
  controls: await page.locator("a, button, input, select").evaluateAll((all) =>
    all.map((it) =>
      [it.tagName, it.getAttribute("aria-label"), it.textContent?.replace(/(Ctrl |⌘)\w/, ""), it.getAttribute("autocomplete")].join("|"),
    ),
  ),
})

test("opens on the same pages as the app, with the same controls and texts", async ({ page, context }) => {
  const app = await context.newPage()
  await openApp(app)
  await connected(page)
  await expect(nav(page)).toBeVisible()
  for (const name of PAGES) {
    await show(app, name)
    await show(page, name)
    expect(await seen(page), name).toEqual(await seen(app))
  }
  await status(app).click()
  await status(page).click()
  expect(await seen(page), "panel").toEqual(await seen(app))
})

test("the form differs from the app only in where the login is kept", async ({ page, context }) => {
  const app = await context.newPage()
  await open(app, { snapshot: signedOut(), login: null })
  await openWeb(page, { snapshot: signedOut(), login: null })
  await expect(title(page)).toHaveText("Connect to your Deco")
  await expect(title(app)).toHaveText("Connect to your Deco")
  const inApp = await seen(app)
  const help = "Used only to sign in. Stored in this device's secure storage."
  expect(inApp.text).toContain(help)
  expect(await seen(page)).toEqual({
    ...inApp,
    text: inApp.text.replace(help, "Used only to sign in. Kept in the server's memory, never saved."),
  })
  await expect(page.getByText(/this device|secure storage/)).toHaveCount(0)
})

test("says that the server is gone, keeps the data and comes back by itself", async ({ page }) => {
  await connected(page)
  await expect(status(page)).toContainText("Connected")
  await setGone(page, true)
  await page.clock.runFor(4000)
  const strip = page.getByRole("status").filter({ hasText: "This page tries again by itself." })
  await expect(strip).toContainText("Server not reachable This page tries again by itself. Showing data from 18:30:00.")
  await expect(strip.getByRole("button")).toHaveCount(0)
  await expect(status(page)).toContainText("Server not reachable")
  await expect(page.getByRole("button", { name: /^(Refresh data|Pause)/ })).toHaveCount(0)
  await expectAccessible(page)
  await status(page).click()
  // Nobody knows the rest, and no button would work.
  await expect(panel(page).getByRole("term")).toHaveText(["Last update"])
  await expect(panel(page).getByRole("button")).toHaveText(["", /^Log/])
  await expect(panel(page).getByRole("switch", { name: "Auto-refresh" })).toBeVisible()
  await expectAccessible(page)

  await setGone(page, false)
  await page.clock.runFor(7000)
  await expect(status(page)).toContainText("Connected")
  for (const cmd of ["connect", "resume_session"]) expect(await commands(page, cmd)).toEqual([])
})

test("starts while the server is gone", async ({ page }) => {
  await openWeb(page, { snapshot: recordedSnapshot(), login: LOGIN, gone: true })
  await page.clock.runFor(100)
  await expect(title(page)).toHaveText("Server not reachable")
  await expect(main(page)).toContainText("This page tries again by itself. Nothing was read from your Deco yet.")
  await expect(status(page)).toContainText("Server not reachable")
  await expect(password(page)).toHaveCount(0)
  await expectAccessible(page)
  await setGone(page, false)
  await page.clock.runFor(10_000)
  await expect(status(page)).toContainText("Connected")
  await status(page).click()
  await expect(panel(page)).toContainText(LOGIN.email)
  for (const cmd of ["connect", "resume_session"]) expect(await commands(page, cmd)).toEqual([])
})

test("only a visible page has a stream, and leaving pauses nothing", async ({ page }) => {
  await connected(page)
  const streams = () => page.evaluate(() => window.__SERVER__.streams)
  const turn = (state: string) =>
    page.evaluate((it) => {
      Object.defineProperty(document, "visibilityState", { configurable: true, get: () => it })
      document.dispatchEvent(new Event("visibilitychange"))
    }, state)
  await expect.poll(streams).toBe(1)
  await turn("hidden")
  expect(await streams()).toBe(0)
  await turn("visible")
  await page.clock.runFor(10)
  await expect.poll(streams).toBe(1)
  for (const cmd of ["pause_session", "resume_session"]) expect(await commands(page, cmd)).toEqual([])
})

test("knows the login that the server keeps", async ({ page }) => {
  await openWeb(page, { snapshot: signedOut(), login: LOGIN })
  await expect(page.getByText("Kept on the server. Leave the password blank to use it.")).toBeVisible()
  await page.getByRole("button", { name: "Forget saved login" }).click()
  await expect(page.getByText("are removed from the server")).toBeVisible()
  await page.getByRole("button", { name: "Forget login" }).click()
  await expect(page.getByText("Kept on the server.")).toHaveCount(0)
})

test.describe("another browser", () => {
  test("can sign in to the Deco", async ({ page }) => {
    await openWeb(page, { snapshot: signedOut(), login: null })
    await expect(title(page)).toHaveText("Connect to your Deco")
    await page.evaluate((it) => (window.__SERVER__.refuse.saved_login = [200 as number, it as unknown as string]), LOGIN)
    await emitWeb(page, recordedSnapshot())
    await status(page).click()
    await expect(panel(page)).toContainText(LOGIN.email)
    expect(await commands(page, "connect")).toEqual([])
  })

  test("is refused while another one signs in, and keeps what was typed", async ({ page }) => {
    await openWeb(page, { snapshot: signedOut(), login: LOGIN, refuse: { connect: [409, "A sign-in is already running."] } })
    await address(page).fill("192.168.68.2")
    await password(page).fill("correct horse")
    await page.keyboard.press("Enter")
    await expect(page.getByRole("alert")).toContainText("A sign-in is already running.")
    await expect(address(page)).toHaveValue("192.168.68.2")
    await expect(password(page)).toHaveValue("")
    expect((await commands(page, "connect")).length).toBe(1)
    await emitWeb(page, { ...signedOut(), status: "connecting" })
    await emitWeb(page, recordedSnapshot())
    await expect(nav(page)).toBeVisible()
    expect((await commands(page, "connect")).length).toBe(1)
  })

  test("locks the sign-in for every page", async ({ page }) => {
    await openWeb(page, { snapshot: signedOut(), login: LOGIN })
    await password(page).fill("half a passw")
    await emitWeb(page, away({ state: "locked" }))
    await expect(title(page)).toHaveText("Enter the password again")
    await expect(page.getByText("Nothing is sent until you press Connect.")).toBeVisible()
    await expect(page.getByText("Kept on the server.")).toHaveCount(0)
    expect(await commands(page, "connect")).toEqual([])
  })
})

test("leaves the keys of the browser alone", async ({ page }) => {
  await connected(page)
  await page.keyboard.press("Control+2")
  await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
  await expect(nav(page).getByRole("button", { name: "Devices" })).not.toHaveAttribute("title", /Ctrl/)
  await page.keyboard.press("Control+f")
  await expect(page.getByRole("dialog")).toHaveCount(0)
})

// Here one thing closes and another opens at once, but the browser moves in its history only later.
for (const from of ["Network", "Devices", "Settings", "Messages"] as const) {
  test(`Back takes one step at a time after Find led from ${from} to a device`, async ({ page }) => {
    await connected(page)
    if (from !== "Network") await show(page, from)
    await page.getByRole("banner").getByRole("button", { name: "Find anything" }).click()
    await page.keyboard.type("studio tablet")
    await expect(page.getByRole("option")).toHaveCount(1)
    await page.keyboard.press("Enter")
    await expect(panel(page)).toBeVisible()

    await show(page, "Settings")
    await main(page).getByRole("button", { name: /^About Deco/ }).click()
    await expect(title(page)).toHaveText("About Deco")
    await page.goBack()
    await expect(title(page)).toHaveText("Settings")
    await page.goBack()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
  })
}

test("Back closes a device that was closed and opened again at once", async ({ page }) => {
  await connected(page)
  const device = main(page).getByRole("button", { name: /^Studio Tablet/ })
  await device.click()
  await expect(panel(page)).toBeVisible()
  // Nobody presses Back before the browser has moved, so wait for that.
  await device.evaluate(
    (it: HTMLElement) =>
      new Promise<void>((moved) => {
        window.addEventListener("popstate", () => moved(), { once: true })
        it.click()
        it.click()
      }),
  )
  await expect(panel(page)).toBeVisible()
  await page.goBack()
  await expect(panel(page)).toHaveCount(0)
  await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
})

test.describe("on a phone", () => {
  test.use({ viewport: { width: 320, height: 640 }, hasTouch: true })

  test("the Back button of the browser goes back in the app", async ({ page }) => {
    await connected(page)
    await show(page, "Settings")
    await status(page).tap()
    await panel(page).getByRole("button", { name: "Forget saved login" }).tap()
    await page.goBack()
    await expect(panel(page).getByRole("button", { name: "Forget login" })).toHaveCount(0)
    await expect(panel(page)).toBeVisible()
    await page.goBack()
    await expect(panel(page)).toHaveCount(0)
    await expect(title(page)).toHaveText("Settings")
    await page.goBack()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
    await page.goForward()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Network")

    // The app's own way back takes the entries away again.
    await show(page, "Settings")
    await status(page).tap()
    await panel(page).getByRole("button", { name: "Close" }).tap()
    await page.goBack()
    await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
  })

  test("every page fits", async ({ page }) => {
    await connected(page)
    for (const name of PAGES) {
      await show(page, name)
      await expect.poll(() => sideways(page), name).toBe(0)
    }
  })
})
