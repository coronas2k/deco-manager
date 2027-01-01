// The interface in a browser instead of an app. The real server is in e2e/server/.
import type { Page } from "@playwright/test"
import type { UiSnapshot } from "../../src/bindings/UiSnapshot.ts"
import { away, expect, expectAccessible, LOGIN, open, recordedSnapshot, signedOut, test } from "../fixtures.ts"
import { main, nav, SCREENS, show, title } from "./pages.ts"
import { commands, emitWeb, openWeb, setGone } from "../web.ts"

const connected = (page: Page, changes: Partial<UiSnapshot> = {}) =>
  openWeb(page, { snapshot: recordedSnapshot(changes), login: LOGIN })

test("opens on the same screens as the app, with the same controls and texts", async ({ page, context }) => {
  // The app first, then the same data in a browser.
  const app = await context.newPage()
  await open(app, { snapshot: recordedSnapshot(), login: LOGIN })
  await connected(page)
  await expect(title(page)).toHaveText("Overview")
  const seen = async (it: Page) => ({
    text: await it.locator("body").innerText(),
    controls: await it.locator("a, button, input, select").evaluateAll((all) =>
      // The shortcuts in the tooltips are a known difference.
      all.map((one) => [one.tagName, one.getAttribute("aria-label"), one.textContent, one.getAttribute("autocomplete")].join("|")),
    ),
  })
  for (const name of SCREENS) {
    await show(app, name)
    await show(page, name)
    expect(await seen(page), name).toEqual(await seen(app))
  }
})

test("the form differs from the app only in where the login is kept", async ({ page, context }) => {
  const app = await context.newPage()
  await open(app, { snapshot: signedOut(), login: null })
  await openWeb(page, { snapshot: signedOut(), login: null })
  await expect(title(page)).toHaveText("Connection")
  await expect(title(app)).toHaveText("Connection")
  const inApp = await app.locator("body").innerText()
  const help = "Used only to sign in. Stored in this device's secure storage."
  expect(inApp).toContain(help)
  expect(await page.locator("body").innerText()).toBe(
    inApp.replace(help, "Used only to sign in. Kept in the server's memory, never saved."),
  )
  await expect(page.getByText(/this device|secure storage/)).toHaveCount(0)
  for (const label of ["Account email", "Account password"]) {
    const kind = await app.getByLabel(label, { exact: true }).getAttribute("autocomplete")
    await expect(page.getByLabel(label, { exact: true })).toHaveAttribute("autocomplete", kind ?? "")
  }
})

test("says that the server is gone, keeps the data and comes back by itself", async ({ page }) => {
  await connected(page)
  await expect(page.getByTestId("connection-status")).toContainText("Connected")
  await setGone(page, true)
  await page.clock.runFor(4000)
  await expect(page.getByText("This page tries again by itself.")).toBeVisible()
  await expect(page.getByTestId("connection-status")).toContainText("Server not reachable")
  await expect(page.getByText("Showing data from")).toBeVisible()
  await expect(page.getByRole("button", { name: "Refresh data now" })).toBeDisabled()
  await expectAccessible(page)
  await show(page, "Connection")
  // Neither a form nor the buttons of a session: none of them would work.
  await expect(main(page).getByRole("button", { name: /Connect|Disconnect|Forget/ })).toHaveCount(0)
  await expect(main(page).getByLabel("Account password")).toHaveCount(0)
  await expect(main(page).getByRole("heading", { name: "Refresh" })).toBeVisible()
  await expectAccessible(page)

  await setGone(page, false)
  await page.clock.runFor(7000)
  await expect(page.getByTestId("connection-status")).toContainText("Connected")
  for (const cmd of ["connect", "resume_session"]) expect(await commands(page, cmd)).toEqual([])
})

test("starts while the server is gone", async ({ page }) => {
  await openWeb(page, { snapshot: recordedSnapshot(), login: LOGIN, gone: true })
  await expect(title(page)).toHaveText("Overview")
  await page.clock.runFor(100)
  await expect(page.getByText("This page tries again by itself.")).toBeVisible()
  await expect(page.getByTestId("connection-status")).toContainText("Server not reachable")
  await expectAccessible(page)
  await setGone(page, false)
  await page.clock.runFor(10_000)
  await expect(page.getByTestId("connection-status")).toContainText("Connected")
  await show(page, "Connection")
  await expect(main(page).getByText(LOGIN.email)).toBeVisible()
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
  await show(page, "Connection")
  await expect(page.getByText("Kept on the server.")).toBeVisible()
  await page.getByRole("button", { name: "Forget saved login" }).click()
  await expect(page.getByText("are removed from the server")).toBeVisible()
  await page.getByRole("button", { name: "Forget login" }).click()
  await expect(page.getByText("Kept on the server.")).toHaveCount(0)
})

test("another browser can sign in to the Deco", async ({ page }) => {
  await openWeb(page, { snapshot: signedOut(), login: null })
  await page.evaluate((it) => (window.__SERVER__.refuse.saved_login = [200 as number, it as unknown as string]), LOGIN)
  await emitWeb(page, recordedSnapshot())
  await expect(page.getByText(LOGIN.email).first()).toBeVisible()
  // Nobody pressed anything here, so the page stays where it is.
  await expect(title(page)).toHaveText("Connection")
})

test("leaves the keys of the browser alone", async ({ page }) => {
  await connected(page)
  await page.keyboard.press("Control+2")
  await expect(title(page)).toHaveText("Overview")
  await expect(nav(page).getByRole("button", { name: "Clients" })).toHaveAttribute("title", "Clients")
})

test.describe("on a phone", () => {
  test.use({ viewport: { width: 320, height: 640 }, hasTouch: true })

  test("the Back button of the browser goes back in the app", async ({ page }) => {
    await connected(page)
    await show(page, "Connection")
    await page.goBack()
    await expect(title(page)).toHaveText("More")
    await page.goBack()
    await expect(title(page)).toHaveText("Overview")
    await page.goForward()
    await expect(title(page)).toHaveText("Overview")

    // The app's own Back takes the entries away again.
    await show(page, "Connection")
    await page.getByRole("button", { name: "Back to More" }).click()
    await expect(title(page)).toHaveText("More")
    await page.goBack()
    await expect(title(page)).toHaveText("Overview")
  })

  test("all screens fit", async ({ page }) => {
    await connected(page)
    for (const name of SCREENS) {
      await show(page, name)
      expect(await page.evaluate(() => document.documentElement.scrollWidth), name).toBeLessThanOrEqual(320)
    }
  })
})

test("a locked sign-in stays locked for every page", async ({ page }) => {
  await openWeb(page, { snapshot: away({ state: "locked" }), login: LOGIN })
  await show(page, "Connection")
  await expect(page.getByText("Nothing is sent until you press Connect.")).toBeVisible()
  await expect(page.getByText("Kept on the server.")).toHaveCount(0)
  expect(await commands(page, "connect")).toEqual([])
})
