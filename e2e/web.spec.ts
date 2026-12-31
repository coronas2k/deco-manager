// The interface in a browser instead of an app. The real server is in e2e/server/.
import type { Page } from "@playwright/test"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { away, expect, expectAccessible, LOGIN, recordedSnapshot, signedOut, smallTargets, test } from "./fixtures.ts"
import { main, nav, SCREENS, show, title } from "./pages.ts"
import { commands, emitWeb, openWeb, setGone } from "./web.ts"

const connected = (page: Page, changes: Partial<UiSnapshot> = {}) =>
  openWeb(page, { snapshot: recordedSnapshot(changes), login: LOGIN })
const access = (page: Page) => page.getByLabel("Access password", { exact: true })

test("asks for the access password first, and shows nothing else", async ({ page }) => {
  await openWeb(page, { snapshot: recordedSnapshot(), login: LOGIN, signedIn: false })
  await expect(title(page)).toHaveText("Sign in to this server")
  await expect(access(page)).toBeFocused()
  await expect(page.getByRole("navigation")).toHaveCount(0)
  await expect(page.getByText(LOGIN.host)).toHaveCount(0)
  await expectAccessible(page)

  await page.keyboard.press("Enter")
  await expect(page.getByText("Enter the access password.")).toBeVisible()
  expect(await commands(page, "sign_in")).toEqual([])

  await access(page).fill("synthetic access")
  await page.keyboard.press("Enter")
  await expect(title(page)).toHaveText("Overview")
  expect(await commands(page, "sign_in")).toEqual([{ password: "synthetic access" }])
  expect(await commands(page, "connect")).toEqual([])
})

test("a refused access password can be typed again", async ({ page }) => {
  const text = "This is not the access password of this server."
  await openWeb(page, { snapshot: recordedSnapshot(), signedIn: false, refuse: { sign_in: [403, text] } })
  await access(page).fill("wrong")
  await page.getByRole("button", { name: "Sign in" }).click()
  await expect(page.getByText(text)).toBeVisible()
  await expect(access(page)).toHaveValue("")
  await expect(access(page)).toBeFocused()
  await expect(access(page)).toHaveAccessibleDescription(text)
  await expectAccessible(page)
})

test("signs out of the server, and leaves the Deco connected", async ({ page }) => {
  await connected(page)
  await show(page, "Connection")
  await page.getByRole("button", { name: "Sign out of this server" }).click()
  await expect(title(page)).toHaveText("Sign in to this server")
  await expect(page.getByText(LOGIN.host)).toHaveCount(0)
  expect(await commands(page, "disconnect")).toEqual([])
})

test("a sign-in that has ended leads to the sign-in page", async ({ page }) => {
  await connected(page)
  await expect(title(page)).toHaveText("Overview")
  await page.evaluate(() => (window.__SERVER__.signedIn = false))
  await page.getByRole("button", { name: "Refresh data now" }).click()
  await expect(title(page)).toHaveText("Sign in to this server")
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
  await expect(main(page).getByRole("heading", { name: "Server not reachable" })).toBeVisible()
  await expect(main(page).getByRole("button", { name: /Disconnect|Sign out/ })).toHaveCount(0)

  await setGone(page, false)
  await page.clock.runFor(7000)
  await expect(page.getByTestId("connection-status")).toContainText("Connected")
  for (const cmd of ["connect", "resume_session"]) expect(await commands(page, cmd)).toEqual([])
})

test("starts while the server is gone", async ({ page }) => {
  await openWeb(page, { snapshot: recordedSnapshot(), login: LOGIN, gone: true })
  await expect(title(page)).toHaveText("Server not reachable")
  await expectAccessible(page)
  await setGone(page, false)
  await page.clock.runFor(10_000)
  await expect(title(page)).toHaveText("Overview")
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

test("says where the password of the Deco goes", async ({ page }) => {
  await openWeb(page, { snapshot: signedOut(), login: null })
  await expect(title(page)).toHaveText("Connection")
  await expect(page.getByText("The server keeps it in memory and never saves it.")).toBeVisible()
  await expect(page.getByText(/this device|secure storage/)).toHaveCount(0)
  // The browser must not offer the password of the server for the Deco.
  await expect(page.getByLabel("Account password")).toHaveAttribute("autocomplete", "new-password")
})

test("knows the login that the server keeps", async ({ page }) => {
  await openWeb(page, { snapshot: signedOut(), login: LOGIN })
  await show(page, "Connection")
  await expect(page.getByText("The server still knows this login.")).toBeVisible()
  await page.getByRole("button", { name: "Forget saved login" }).click()
  await expect(page.getByText("for everybody who uses it")).toBeVisible()
  await page.getByRole("button", { name: "Forget login" }).click()
  await expect(page.getByText("The server still knows this login.")).toHaveCount(0)
})

test("says that the connection is shared", async ({ page }) => {
  await connected(page)
  await show(page, "Connection")
  await expect(page.getByText("Everybody who uses this server shares this connection.")).toBeVisible()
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

  test("the sign-in page fits and has large targets", async ({ page }) => {
    await openWeb(page, { snapshot: signedOut(), signedIn: false })
    await expect(access(page)).toBeVisible()
    expect(await smallTargets(page)).toEqual([])
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320)
    await expectAccessible(page)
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
  await expect(page.getByText("The server still knows this login.")).toHaveCount(0)
  expect(await commands(page, "connect")).toEqual([])
})
