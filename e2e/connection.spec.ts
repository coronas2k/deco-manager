import type { Page } from "@playwright/test"
import type { UiConnection } from "../src/bindings/UiConnection.ts"
import { away, calls, expect, LOGIN, open, PULLED_AT, recordedSnapshot, sent, test } from "./fixtures.ts"

const title = (page: Page) => page.getByRole("heading", { level: 1 })
const nav = (page: Page) => page.getByRole("navigation", { name: "Main" })
const status = (page: Page) => page.getByTestId("connection-status")
const emit = (page: Page, snap: ReturnType<typeof recordedSnapshot>) => page.evaluate((it) => window.__EMIT__(it), snap)

const NOW = PULLED_AT + 5
const SINCE = "Showing data from 18:30:00."

const STATES: {
  connection: Partial<UiConnection>
  word: string
  loud?: boolean
  banner: string[]
  buttons: string[]
}[] = [
  {
    connection: { state: "locked" },
    word: "Sign-in stopped",
    loud: true,
    banner: [
      "Sign-in stopped",
      "The Deco rejected the password. Nothing will be tried again until you enter it, because repeated attempts can lock the account.",
    ],
    buttons: ["Enter password"],
  },
  {
    connection: { state: "paused" },
    word: "Paused",
    banner: ["Paused", `The TP-Link Deco app can sign in now. ${SINCE}`],
    buttons: ["Resume"],
  },
  {
    connection: { state: "waiting", retry_at_unix: NOW + 42 },
    word: "Waiting",
    banner: ["The TP-Link Deco app is using the Deco", "Trying again in 0:42.", SINCE],
    buttons: ["Try now", "Pause"],
  },
  {
    connection: { state: "unreachable" },
    word: "Not reachable",
    banner: [
      "Can't reach your Deco",
      `Connect to your home Wi-Fi and try again. If you are at home, check that Deco may use the local network in the system settings. ${SINCE}`,
    ],
    buttons: ["Try again"],
  },
  {
    connection: { state: "host_key_changed", old_fingerprint: "SHA256:old", new_fingerprint: "SHA256:new" },
    word: "Not trusted",
    loud: true,
    banner: ["This Deco's identity has changed", "Nothing was sent. Check it on the Connection screen before you continue."],
    buttons: ["Review"],
  },
]

test.describe("reasons to stay away from the router", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  for (const { connection, word, loud, banner, buttons } of STATES) {
    test(`${connection.state}: says so and keeps the data`, async ({ page }) => {
      await open(page, { snapshot: away(connection), login: LOGIN })
      await expect(status(page)).toHaveText(`${word}Updated 18:30:00`)
      const place = page.locator("div.page-x").getByRole(loud ? "alert" : "status")
      const box = place.filter({ hasText: banner[0] })
      for (const text of banner) await expect(box).toContainText(text)
      await expect(box.getByRole("button")).toHaveText(buttons)
      await expect(page.getByText("Main Deco, at 18:30:00")).toBeVisible()
      await expect(nav(page).getByRole("button", { name: "Connection, needs attention" })).toBeVisible()
      await expect(page.getByRole("button", { name: "Refresh data now" })).toBeDisabled()
      // Nothing is tried again without the user.
      await page.clock.runFor(120_000)
      for (const cmd of ["pull", "connect", "resume_session"]) expect(await calls(page, cmd)).toBe(0)
    })
  }

  test("unsupported: says so and shows no data", async ({ page }) => {
    await open(page, { snapshot: away({ state: "unsupported" }), login: LOGIN })
    await expect(status(page)).toHaveText("Not supported")
    const alert = page.getByRole("alert")
    await expect(alert).toContainText("This Deco is not supported")
    await expect(alert).toContainText("It accepts only a TLS connection, which this app cannot use yet.")
    await expect(alert.getByRole("button")).toHaveText(["Go to Connection"])
    await expect(page.getByText("No data yet")).toBeVisible()
    await expect(page.getByText("Main Hall")).toHaveCount(0)
  })

  test("counts down without announcing each second", async ({ page }) => {
    await open(page, { snapshot: away({ state: "waiting", retry_at_unix: NOW + 42 }), login: LOGIN })
    const countdown = page.getByText("Trying again in 0:42.")
    await expect(countdown).toHaveAttribute("aria-hidden", "true")
    await page.clock.runFor(2000)
    await expect(page.getByText("Trying again in 0:40.")).toBeVisible()
    await expect(page.getByText("Trying again soon.", { exact: true })).toHaveCount(1)
  })

  test("pauses from the page bar and resumes from the banner", async ({ page }) => {
    await open(page, { snapshot: recordedSnapshot(), login: LOGIN })
    const pause = page.getByRole("banner").getByRole("button", { name: "Pause and let the TP-Link Deco app connect" })
    await pause.focus()
    await pause.press("Enter")
    expect(await sent(page, "pause_session")).toEqual([{ background: false }])
    await emit(page, away({ state: "paused" }))
    await expect(pause).toHaveCount(0)
    await expect(title(page)).toBeFocused()
    await page.getByRole("button", { name: "Resume" }).click()
    expect(await calls(page, "resume_session")).toBe(1)
  })

  test("tries again only when asked", async ({ page }) => {
    await open(page, { snapshot: away({ state: "unreachable" }), login: LOGIN })
    await page.getByRole("button", { name: "Try again" }).click()
    expect(await sent(page, "connect")).toEqual([{ host: LOGIN.host, email: LOGIN.email, password: null }])
    await expect(status(page)).toContainText("Connecting")
  })

  test("shows the sentence of a refused step", async ({ page }) => {
    const refuse = { resume_session: "Wait a few seconds before the next try." }
    await open(page, { snapshot: away({ state: "waiting", retry_at_unix: NOW + 42 }), login: LOGIN, refuse })
    await page.getByRole("button", { name: "Try now" }).click()
    await expect(page.getByRole("alert")).toContainText(refuse.resume_session)
  })
})

test.describe("a phone that leaves the app", () => {
  test.use({
    viewport: { width: 412, height: 915 },
    hasTouch: true,
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/140.0 Mobile Safari/537.36",
  })

  const turn = (page: Page, state: "hidden" | "visible") =>
    page.evaluate((value) => {
      Object.defineProperty(document, "visibilityState", { value, configurable: true })
      document.dispatchEvent(new Event("visibilitychange"))
    }, state)

  test("frees the router and comes back once with the last data", async ({ page }) => {
    await open(page, { snapshot: recordedSnapshot(), login: LOGIN })
    await turn(page, "hidden")
    expect(await sent(page, "pause_session")).toEqual([{ background: true }])
    await emit(page, recordedSnapshot({ status: "disconnected" }))
    await page.clock.runFor(60_000)
    expect(await calls(page, "pull")).toBe(0)
    await turn(page, "visible")
    expect(await calls(page, "resume_session")).toBe(1)
    await expect(status(page)).toHaveText("Connecting· 18:30:00")
    await expect(page.getByText("Main Deco, at 18:30:00")).toBeVisible()
    await expect(page.locator("[aria-busy=true]")).toHaveCount(0)
    await emit(page, recordedSnapshot({ pulled_at_unix: PULLED_AT + 66 }))
    await expect(status(page)).toHaveText("Connected· 18:31:06")
  })

  test("leaves the user's own pause alone", async ({ page }) => {
    await open(page, { snapshot: away({ state: "paused" }), login: LOGIN })
    await turn(page, "hidden")
    await turn(page, "visible")
    expect(await calls(page, "pause_session")).toBe(0)
    expect(await calls(page, "resume_session")).toBe(0)
    await expect(status(page)).toContainText("Paused")
  })
})

test("a hidden window on a computer only stops refreshing", async ({ page }) => {
  await open(page, { snapshot: recordedSnapshot(), login: LOGIN })
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "hidden", configurable: true })
    document.dispatchEvent(new Event("visibilitychange"))
  })
  await page.clock.runFor(60_000)
  for (const cmd of ["pause_session", "pull"]) expect(await calls(page, cmd)).toBe(0)
})
