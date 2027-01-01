// Signing in, every state that needs an answer, the strips and the Connection panel.
import type { Page } from "@playwright/test"
import type { UiConnection } from "../src/bindings/UiConnection.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import {
  away,
  calls,
  connected,
  emit,
  expect,
  expectAccessible,
  LOGIN,
  open,
  pressBack,
  PULLED_AT,
  recordedSnapshot,
  sent,
  signedOut,
  test,
} from "./fixtures.ts"
import { main, nav, panel, show, sideways, smallTargets, status, title } from "./pages.ts"

const NOW = PULLED_AT + 5
const SINCE = "Showing data from 18:30:00."
const SECRET = "correct horse"
const FAILED = "No Deco answered at this address."
const KEYS = { state: "host_key_changed", old_fingerprint: "SHA256:old", new_fingerprint: "SHA256:new" } as const

const field = (page: Page, name: string) => page.getByRole("textbox", { name })
const address = (page: Page) => page.getByRole("combobox", { name: "Deco address" })
const password = (page: Page) => page.getByLabel("Account password", { exact: true })
const button = (page: Page, name: string) => main(page).getByRole("button", { name, exact: true })
const question = (page: Page, name: RegExp | string) => page.getByRole("group", { name })

/** A state in which nothing was read yet. */
const empty = (connection: Partial<UiConnection>, changes: Partial<UiSnapshot> = {}): UiSnapshot => ({
  ...signedOut(),
  host: LOGIN.host,
  error: connection.state === "locked" ? "The Deco refused the email or password." : "",
  ...changes,
  connection: { ...signedOut().connection, ...connection },
})

async function openPanel(page: Page, snapshot = recordedSnapshot(), login: typeof LOGIN | null = LOGIN) {
  await open(page, { snapshot, login })
  if (await button(page, "See the last reading").count()) await button(page, "See the last reading").click()
  await status(page).click()
  await expect(panel(page).getByRole("heading", { name: "Connection" })).toBeVisible()
}

const nothingTried = async (page: Page) => {
  await page.clock.runFor(120_000)
  for (const cmd of ["pull", "connect", "resume_session"]) expect(await calls(page, cmd)).toBe(0)
}

const STRIPS: { connection: Partial<UiConnection>; word: string; loud?: boolean; text: (string | RegExp)[]; action: string }[] = [
  {
    connection: { state: "locked" },
    word: "Sign-in stopped",
    loud: true,
    text: [
      "Sign-in stopped",
      `The Deco refused the email or password. Nothing will be tried again until you enter the password. ${SINCE}`,
    ],
    action: "Enter password",
  },
  {
    connection: { state: "paused" },
    word: "Paused",
    text: ["Paused", `The TP-Link Deco app can sign in now. ${SINCE}`],
    action: "Resume",
  },
  {
    connection: { state: "waiting", retry_at_unix: NOW + 42 },
    word: "Waiting",
    text: ["The TP-Link Deco app is using the Deco", /Trying again in 0:[34]\d\./, SINCE],
    action: "Pause",
  },
  {
    connection: { state: "unreachable" },
    word: "Not reachable",
    text: [
      "Can't reach your Deco",
      `Connect to your home Wi-Fi and try again. If you are at home, check that Deco may use the local network in the system settings. ${SINCE}`,
    ],
    action: "Try again",
  },
  {
    connection: KEYS,
    word: "Not trusted",
    loud: true,
    text: ["This Deco's identity has changed", `Nothing was sent. Check it before you continue. ${SINCE}`],
    action: "Review",
  },
]

test.describe("reasons to stay away from the router", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  for (const { connection, word, loud, text, action } of STRIPS) {
    test(`${connection.state}: says so on every page and keeps the data`, async ({ page }) => {
      await open(page, { snapshot: away(connection), login: LOGIN })
      if (loud) await button(page, "See the last reading").click()
      await expect(status(page)).toHaveText(`${word}Updated 18:30:00`)
      const strip = page.getByRole(loud ? "alert" : "status").filter({ has: page.locator("[data-slot=alert]") })
      for (const name of ["Network", "Devices", "Settings", "Messages"] as const) {
        await show(page, name)
        for (const it of text) await expect(strip).toContainText(it)
        await expect(strip.getByRole("button")).toHaveText([action])
      }
      await expect(page.getByRole("button", { name: "Refresh data now" })).toHaveCount(0)
      // Nothing is tried again without the user.
      await nothingTried(page)
    })
  }

  test("failed: keeps the data, and each press tries once", async ({ page }) => {
    await open(page, { snapshot: recordedSnapshot({ status: "failed", error: FAILED }), login: LOGIN })
    await expect(page.getByRole("alert")).toContainText(`Connection failed ${FAILED} ${SINCE}`)
    await nothingTried(page)
    await page.getByRole("alert").getByRole("button", { name: "Try again" }).click()
    expect(await sent(page, "pull")).toEqual([{ byUser: true }])
    expect(await calls(page, "connect")).toBe(0)
  })

  test("old data: says how old, and refreshes on request", async ({ page }) => {
    await connected(page, { pulled_at_unix: PULLED_AT - 12 * 60 })
    await page.clock.runFor(6000)
    const strip = page.getByRole("status").filter({ hasText: "This data may be out of date" })
    await expect(strip).toContainText("Last updated 18:18:00, 12 minutes ago.")
    await expect(strip.getByText("12 minutes ago")).toHaveAttribute("aria-hidden", "true")
    await strip.getByRole("button", { name: "Refresh" }).click()
    expect(await sent(page, "pull")).toEqual([{ byUser: true }])
  })

  test("a partial read: says what is missing and leads to the log", async ({ page }) => {
    await connected(page, { sync_summary: "Could not read: UPnP." })
    const strip = page.getByRole("status").filter({ hasText: "Some information could not be read" })
    await expect(strip).toContainText("Could not read: UPnP.")
    await strip.getByRole("button", { name: "View log" }).click()
    await expect(title(page)).toHaveText("Settings")
  })

  test("unsupported: says so and shows no data", async ({ page }) => {
    await open(page, { snapshot: away({ state: "unsupported" }), login: LOGIN })
    await expect(status(page)).toHaveText("Not supported")
    await expect(title(page)).toHaveText("This Deco is not supported")
    await expect(main(page)).toContainText("It accepts only a TLS connection, which this app cannot use yet.")
    await expect(nav(page)).toHaveCount(0)
    await expect(page.getByText("Main Hall")).toHaveCount(0)
  })

  for (const [where, snapshot] of [
    ["strip", away({ state: "waiting", retry_at_unix: NOW + 42 })],
    ["page", empty({ state: "waiting", retry_at_unix: NOW + 42 })],
  ] as const) {
    test(`counts down without announcing each second: ${where}`, async ({ page }) => {
      await open(page, { snapshot, login: LOGIN })
      const countdown = page.getByText(/^Trying again in 0:\d\d\.$/)
      await expect(countdown).toHaveAttribute("aria-hidden", "true")
      const seconds = async () => Number((await countdown.textContent())!.slice(-3, -1))
      const before = await seconds()
      await page.clock.runFor(2000)
      // The clock of the page also runs by itself.
      await expect.poll(seconds).toBeLessThanOrEqual(before - 2)
      await expect(page.getByText("Trying again soon.", { exact: true })).toHaveCount(1)
    })
  }

  test("pauses from the page bar and resumes from the strip", async ({ page }) => {
    await connected(page)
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

  test("a button of a strip does not turn into another one under the focus", async ({ page }) => {
    await open(page, { snapshot: away({ state: "waiting", retry_at_unix: NOW + 42 }), login: LOGIN })
    const pause = page.getByRole("button", { name: "Pause", exact: true })
    await pause.focus()
    await pause.press("Enter")
    await emit(page, away({ state: "paused" }))
    await page.keyboard.press("Enter")
    expect(await calls(page, "resume_session")).toBe(0)
  })

  test("tries again only when asked", async ({ page }) => {
    await open(page, { snapshot: away({ state: "unreachable" }), login: LOGIN })
    await page.getByRole("button", { name: "Try again" }).click()
    expect(await calls(page, "resume_session")).toBe(1)
    await emit(page, recordedSnapshot({ status: "connecting" }))
    await expect(status(page)).toContainText("Connecting")
  })

  test("shows the sentence of a refused step", async ({ page }) => {
    const refuse = { pause_session: "Not connected to a Deco." }
    const waiting = away({ state: "waiting", retry_at_unix: NOW + 42 }, { sync_summary: "Could not read: UPnP." })
    await open(page, { snapshot: waiting, login: LOGIN, refuse })
    const connection = page.getByRole("status").filter({ hasText: "is using the Deco" })
    await connection.getByRole("button", { name: "Pause" }).click()
    await expect(page.getByRole("alert")).toContainText(`The app could not do that ${refuse.pause_session}`)
    // Two lines at most, the one about the connection first.
    await expect(page.getByText("Could not read: UPnP.")).toHaveCount(0)
    const top = async (text: string) => (await page.getByText(text).boundingBox())!.y
    expect(await top("is using the Deco")).toBeLessThan(await top("The app could not do that"))
    // The state is reported again, before or after the refusal.
    await emit(page, waiting)
    await expect(page.getByRole("alert")).toContainText(refuse.pause_session)
    await emit(page, recordedSnapshot())
    await expect(page.getByRole("alert")).toHaveText("")
  })

  test("says why the sign-in stopped, also when nobody refused the password", async ({ page }) => {
    const error = "The connection ended before the Deco answered the sign-in. It may count as a failed one."
    await open(page, { snapshot: away({ state: "locked" }, { error }), login: LOGIN })
    await expect(page.getByRole("alert")).toContainText(`${error} Nothing will be tried again`)
    await expect(page.getByRole("alert")).not.toContainText("refused")
    await button(page, "See the last reading").click()
    await expect(page.getByRole("alert")).toContainText(`${error} Nothing will be tried again`)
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
    await connected(page)
    await turn(page, "hidden")
    expect(await sent(page, "pause_session")).toEqual([{ background: true }])
    await emit(page, recordedSnapshot({ status: "disconnected" }))
    await page.clock.runFor(60_000)
    expect(await calls(page, "pull")).toBe(0)
    await turn(page, "visible")
    expect(await calls(page, "resume_session")).toBe(1)
    await expect(status(page)).toContainText("Connecting")
    await expect(nav(page)).toBeVisible()
    await expect(page.locator("[aria-busy=true]")).toHaveCount(0)
    await emit(page, recordedSnapshot({ pulled_at_unix: PULLED_AT + 66 }))
    await expect(status(page)).toContainText("Connected")
  })

  test("leaves the user's own pause alone", async ({ page }) => {
    await open(page, { snapshot: away({ state: "paused" }), login: LOGIN })
    // The session hears of both, and keeps the pause until Resume.
    await turn(page, "hidden")
    await turn(page, "visible")
    expect(await sent(page, "pause_session")).toEqual([{ background: true }])
    expect(await calls(page, "resume_session")).toBe(1)
    await expect(status(page)).toContainText("Paused")
    await page.getByRole("button", { name: "Resume" }).click()
    expect(await calls(page, "resume_session")).toBe(2)
  })

  test("tells the session also while the login store has not answered", async ({ page }) => {
    // The saved login can still be on its way, and must not be used unseen.
    await open(page, { snapshot: signedOut(), login: "locked" })
    await turn(page, "hidden")
    expect(await sent(page, "pause_session")).toEqual([{ background: true }])
    await turn(page, "visible")
    expect(await calls(page, "resume_session")).toBe(1)
    await expect(status(page)).toContainText("Signed out")
  })
})

test("a hidden window on a computer only stops refreshing", async ({ page }) => {
  await connected(page)
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "hidden", configurable: true })
    document.dispatchEvent(new Event("visibilitychange"))
  })
  await page.clock.runFor(60_000)
  for (const cmd of ["pause_session", "pull"]) expect(await calls(page, cmd)).toBe(0)
})

test.describe("signing in", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  const traces = (page: Page) =>
    page.evaluate(() => JSON.stringify([document.documentElement.outerHTML, { ...localStorage }, { ...sessionStorage }, location.href]))

  test("asks for everything that is missing and sends nothing", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(button(page, "Forget saved login")).toHaveCount(0)
    await button(page, "Connect").click()
    for (const [input, error] of [
      [address(page), "Enter the Deco address."],
      [field(page, "Account email"), "Enter the account email."],
      [password(page), "Enter the account password."],
    ] as const) {
      await expect(input).toHaveAccessibleDescription(error)
      await expect(input).toHaveAttribute("aria-invalid", "true")
    }
    await expect(address(page)).toBeFocused()
    await address(page).fill("192.168.68.1")
    await expect(page.getByText("Enter the Deco address.")).toHaveCount(0)
    await page.keyboard.press("Enter")
    await expect(field(page, "Account email")).toBeFocused()
    expect(await calls(page, "connect")).toBe(0)
  })

  test("sends the password once and keeps no trace of it", async ({ page }) => {
    const heard: string[] = []
    page.on("console", (message) => heard.push(message.text()))
    await open(page, { snapshot: signedOut() })
    await address(page).fill(" 192.168.68.1 ")
    await field(page, "Account email").fill("home@example.com")
    await password(page).fill(SECRET)
    // Only the field holds it, also before it is sent.
    expect(await traces(page)).not.toContain(SECRET)
    await page.keyboard.press("Enter")
    expect(await sent(page, "connect")).toEqual([
      { host: "192.168.68.1", email: "home@example.com", password: SECRET },
    ])
    await expect(password(page)).toHaveValue("")
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(button(page, "Connecting…")).toHaveAttribute("aria-disabled", "true")
    for (const input of [address(page), field(page, "Account email"), password(page)]) {
      await expect(input).toHaveAttribute("readonly", "")
    }
    await button(page, "Connecting…").click({ force: true })
    await password(page).press("Enter")
    expect(await calls(page, "connect")).toBe(1)
    expect(await traces(page)).not.toContain(SECRET)
    const values = await page.locator("input").evaluateAll((all) => all.map((it) => (it as HTMLInputElement).value))
    expect(values.join()).not.toContain(SECRET)
    expect(heard.join()).not.toContain(SECRET)
    await emit(page, recordedSnapshot())
    await expect(nav(page).locator("[aria-current]")).toHaveText("Network")
  })

  test("two quick presses make one attempt, and the page waits for its answer", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: LOGIN })
    await button(page, "Connect").dblclick()
    await page.keyboard.press("Enter")
    expect(await sent(page, "connect")).toEqual([{ ...LOGIN, password: null }])
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(button(page, "Connecting…")).toBeVisible()
  })

  test("keeps the address and email, not the password, after a failure", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await address(page).fill("192.168.68.1")
    await field(page, "Account email").fill("home@example.com")
    await password(page).fill(SECRET)
    await button(page, "Connect").click()
    await emit(page, { ...signedOut(), status: "failed", error: "The Deco did not answer." })
    await expect(page.getByRole("alert")).toContainText("Connection failedThe Deco did not answer.")
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(address(page)).toHaveValue("192.168.68.1")
    await expect(field(page, "Account email")).toHaveValue("home@example.com")
    await expect(password(page)).toHaveValue("")
    await page.clock.runFor(3_600_000)
    expect(await calls(page, "connect")).toBe(1)
  })

  test("a refused command tries nothing, says why and keeps the form", async ({ page }) => {
    const refuse = { connect: "Enter the email address of the TP-Link account." }
    await open(page, { snapshot: signedOut(), refuse })
    await address(page).fill("192.168.68.1")
    await field(page, "Account email").fill("nobody")
    await password(page).fill(SECRET)
    await button(page, "Connect").click()
    await expect(page.getByRole("alert")).toContainText(`The app could not do that${refuse.connect}`)
    await expect(button(page, "Connect")).not.toHaveAttribute("aria-disabled")
    await expect(field(page, "Account email")).toHaveValue("nobody")
    await expect(password(page)).toHaveValue("")
    expect(await calls(page, "connect")).toBe(1)
    // An attempt that somebody else begins later is not this one.
    await emit(page, { ...signedOut(), status: "connecting" })
    await expect(main(page).locator("[aria-busy=true]")).toBeVisible()
  })

  test("takes a blank password only for the saved login", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: LOGIN })
    await expect(page.getByText("Saved on this device. Leave the password blank to use it.")).toBeVisible()
    await field(page, "Account email").fill("other@example.com")
    await expect(page.getByText("Used only to sign in. Stored in this device's secure storage.")).toBeVisible()
    await button(page, "Connect").click()
    await expect(password(page)).toHaveAccessibleDescription("Enter the account password.")
    expect(await calls(page, "connect")).toBe(0)
    await field(page, "Account email").fill(LOGIN.email)
    await button(page, "Connect").click()
    expect(await sent(page, "connect")).toEqual([{ ...LOGIN, password: null }])
  })

  test("shows the typed password only on request", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await expect(password(page)).toHaveAttribute("type", "password")
    await password(page).fill(SECRET)
    await page.getByRole("button", { name: "Show password" }).click()
    await expect(password(page)).toHaveAttribute("type", "text")
    await page.getByRole("button", { name: "Hide password" }).click()
    await expect(password(page)).toHaveAttribute("type", "password")
    // The next password starts hidden.
    await page.getByRole("button", { name: "Show password" }).click()
    await password(page).fill("")
    await expect(password(page)).toHaveAttribute("type", "password")
  })

  test("says when this device cannot save the password", async ({ page }) => {
    const cannot = "This device cannot save the password. You will need it again next time."
    const snapshot = recordedSnapshot()
    snapshot.connection.login_not_saved = true
    await openPanel(page, snapshot, null)
    await expect(panel(page)).toContainText("Not saved")
    await expect(panel(page)).toContainText(cannot)
    const out = signedOut()
    out.connection.login_not_saved = true
    await emit(page, out)
    await expect(main(page)).toContainText(cannot)
  })

  test("forgets the login from the form, and only after a second yes", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: LOGIN })
    const forget = button(page, "Forget saved login")
    await forget.click()
    await expect(button(page, "Cancel")).toBeFocused()
    await page.keyboard.press("Escape")
    await expect(forget).toBeFocused()
    await forget.click()
    await button(page, "Forget login").click()
    await expect(forget).toHaveCount(0)
    await expect(title(page)).toBeFocused()
    await expect(page.getByText("Saved on this device.")).toHaveCount(0)
    expect(await calls(page, "forget_login")).toBe(1)
    // None of these buttons submits the form.
    expect(await calls(page, "connect")).toBe(0)
  })
})

test.describe("finding a Deco", () => {
  test.use({ viewport: { width: 960, height: 640 } })
  const FOUND = [
    { ip: "192.168.68.1", model: "X55Pro" },
    { ip: "192.168.68.9", model: "" },
  ]
  const spoken = (page: Page, text: string) => page.locator("form").getByRole("status").filter({ hasText: text })

  test("picks one with the keyboard", async ({ page }) => {
    await open(page, { snapshot: signedOut(), found: FOUND })
    await address(page).focus()
    await page.keyboard.press("ArrowDown")
    await expect(address(page)).toHaveAttribute("aria-expanded", "true")
    await expect(spoken(page, "2 Decos found")).toHaveCount(1)
    await expect(page.getByRole("option")).toHaveText(["192.168.68.1X55Pro", "192.168.68.9"])
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("ArrowDown")
    await expect(page.getByRole("option").nth(1)).toHaveAttribute("data-highlighted")
    await page.keyboard.press("Enter")
    await expect(address(page)).toHaveValue("192.168.68.9")
    await expect(address(page)).toBeFocused()
    await expect(page.getByRole("option")).toHaveCount(0)
    expect(await calls(page, "connect")).toBe(0)
  })

  test("picks one with the mouse", async ({ page }) => {
    await open(page, { snapshot: signedOut(), found: FOUND })
    await page.getByRole("button", { name: "Toggle suggestions" }).click()
    await page.getByRole("option", { name: "X55Pro" }).click()
    await expect(address(page)).toHaveValue("192.168.68.1")
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
  })

  test("searches once and leaves the typing alone", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await address(page).focus()
    await page.keyboard.press("ArrowDown")
    await expect(spoken(page, "Looking for Decos…")).toHaveCount(1)
    await page.keyboard.type("10.0.0.1")
    await expect(address(page)).toHaveAttribute("aria-expanded", "true")
    await page.keyboard.press("Escape")
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
    await expect(address(page)).toHaveValue("10.0.0.1")
    await page.keyboard.type("2")
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
    await page.keyboard.press("ArrowDown")
    await expect(address(page)).toHaveAttribute("aria-expanded", "true")
    expect(await calls(page, "discover")).toBe(1)
    await field(page, "Account email").focus()
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
  })

  for (const [found, text] of [
    [[], "No Decos found on this network. Type the address instead."],
    ["This device is not on a local network.", "This device is not on a local network."],
  ] as const) {
    test(`offers another search after: ${text}`, async ({ page }) => {
      await open(page, { snapshot: signedOut(), found: found as [] | string })
      await page.getByRole("button", { name: "Toggle suggestions" }).click()
      await expect(spoken(page, text)).toHaveCount(1)
      await expect(page.getByText(text).filter({ visible: true }).first()).toBeVisible()
      await page.getByRole("button", { name: "Search again" }).click()
      await expect.poll(() => calls(page, "discover")).toBe(2)
      expect(await calls(page, "connect")).toBe(0)
    })
  }
})

test.describe("the panel", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("shows the session and disconnects without asking", async ({ page }) => {
    await openPanel(page)
    await expect(panel(page)).toContainText("Connected")
    await expect(panel(page).getByRole("definition")).toContainText(["192.168.68.1", "home@example.com", "18:30:00"])
    await panel(page).getByRole("button", { name: "Disconnect" }).click()
    expect(await calls(page, "disconnect")).toBe(1)
    expect(await calls(page, "forget_login")).toBe(0)
    await expect(address(page)).toHaveValue(LOGIN.host)
    await expect(page.getByText("Saved on this device. Leave the password blank to use it.")).toBeVisible()
    await expect(title(page)).toBeFocused()
    await expect(nav(page)).toHaveCount(0)
  })

  test("forgets the login only after a second yes", async ({ page }) => {
    await openPanel(page)
    const forget = panel(page).getByRole("button", { name: "Forget saved login" })
    const asked = question(page, /^The address, email and password are removed from this device\./)
    await forget.click()
    await expect(asked.getByRole("button", { name: "Cancel" })).toBeFocused()
    await page.keyboard.press("Enter")
    await expect(asked).toHaveCount(0)
    await expect(forget).toBeFocused()
    await forget.click()
    await page.keyboard.press("Escape")
    await expect(asked).toHaveCount(0)
    await expect(panel(page)).toBeVisible()
    expect(await calls(page, "forget_login")).toBe(0)
    await forget.click()
    await asked.getByRole("button", { name: "Forget login" }).click()
    expect(await calls(page, "forget_login")).toBe(1)
    await expect(forget).toHaveCount(0)
    await expect(asked).toHaveCount(0)
    await expect(panel(page)).toContainText("Not saved")
    await expect(title(page)).toBeFocused()
  })

  test("stops and starts the automatic refresh, also after a restart", async ({ page }) => {
    await openPanel(page)
    const auto = panel(page).getByRole("switch", { name: "Auto-refresh" })
    await expect(auto).toBeChecked()
    await auto.click()
    await expect(auto).not.toBeChecked()
    await page.clock.runFor(60_000)
    expect(await calls(page, "pull")).toBe(0)
    expect(await page.evaluate(() => localStorage.getItem("deco-auto-refresh"))).toBe("off")
    await auto.click()
    await page.clock.runFor(15_000)
    expect(await calls(page, "pull")).toBe(1)
  })

  test("counts the calls and leads to the log", async ({ page }) => {
    const log = [1, 2, 3, 4].map((i) => ({ when: `18:29:0${i}`, endpoint: `0x400${i}`, note: `Note ${i}`, ok: i !== 2 }))
    await openPanel(page, recordedSnapshot({ log: [] }))
    const row = panel(page).getByRole("button", { name: /^Log/ })
    await expect(row).toHaveText("LogNo calls yet")
    await emit(page, recordedSnapshot({ log }))
    await expect(row).toHaveText("Log3 ok · 1 failed")
    await row.click()
    await expect(title(page)).toHaveText("Settings")
  })

  const failed = recordedSnapshot({ status: "failed", error: FAILED })
  for (const [name, snapshot, first, cmd, args] of [
    ["connected", recordedSnapshot(), "Pause", "pause_session", { background: false }],
    ["connecting", recordedSnapshot({ status: "connecting" }), "Pause", "pause_session", { background: false }],
    ["stale", recordedSnapshot({ pulled_at_unix: PULLED_AT - 600 }), "Pause", "pause_session", { background: false }],
    ["waiting", away({ state: "waiting", retry_at_unix: NOW + 42 }), "Pause", "pause_session", { background: false }],
    ["paused", away({ state: "paused" }), "Resume", "resume_session", {}],
    ["unreachable", away({ state: "unreachable" }), "Try again", "resume_session", {}],
    ["failed", failed, "Try again", "pull", { byUser: true }],
    ["locked", away({ state: "locked" }), undefined],
    ["identity", away(KEYS), undefined],
  ] as const) {
    test(`${name}: ${first ?? "no button for the connection"}`, async ({ page }) => {
      await openPanel(page, snapshot)
      const names = ["Disconnect", "Forget saved login"]
      await expect(panel(page).locator(".panel-actions").getByRole("button")).toHaveText(first ? [first, ...names] : names)
      if (first) {
        await panel(page).getByRole("button", { name: first, exact: true }).click()
        expect(await sent(page, cmd)).toEqual([args])
      }
      expect(await calls(page, "connect")).toBe(0)
    })
  }
})

test.describe("what each state offers", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  for (const [name, snapshot] of [
    ["with data", away({ state: "locked" })],
    ["without data", empty({ state: "locked" })],
  ] as const) {
    test(`locked ${name}: wants the password again, and no blank one`, async ({ page }) => {
      await open(page, { snapshot, login: LOGIN })
      await expect(title(page)).toHaveText("Enter the password again")
      await expect(password(page)).toBeFocused()
      await expect(page.getByText("Nothing is sent until you press Connect.")).toBeVisible()
      await expect(main(page)).toContainText(`${LOGIN.email}Deco at ${LOGIN.host}`)
      await expect(page.getByText("Leave the password blank")).toHaveCount(0)
      await expect(button(page, "See the last reading")).toHaveCount(name === "with data" ? 1 : 0)
      await page.keyboard.press("Enter")
      await expect(password(page)).toHaveAccessibleDescription("Enter the account password.")
      await button(page, "Connect").click()
      expect(await calls(page, "connect")).toBe(0)
      await password(page).fill(SECRET)
      await page.keyboard.press("Enter")
      expect(await sent(page, "connect")).toEqual([{ ...LOGIN, password: SECRET }])
      // Also over old data, the page stays until the answer is there.
      await expect(title(page)).toHaveText("Enter the password again")
      await expect(button(page, "Connecting…")).toBeVisible()
      await emit(page, snapshot)
      await expect(password(page)).toHaveValue("")
      await page.keyboard.press("Enter")
      await page.clock.runFor(3_600_000)
      expect(await calls(page, "connect")).toBe(1)
    })
  }

  test("locked: Change keeps both values and unlocks nothing", async ({ page }) => {
    await open(page, { snapshot: away({ state: "locked" }), login: LOGIN })
    await button(page, "Change").click()
    await expect(address(page)).toBeFocused()
    await expect(address(page)).toHaveValue(LOGIN.host)
    await expect(field(page, "Account email")).toHaveValue(LOGIN.email)
    await page.keyboard.press("Enter")
    await expect(password(page)).toHaveAccessibleDescription("Enter the account password.")
    await expect(page.getByText("Leave the password blank")).toHaveCount(0)
    await expect(status(page)).toContainText("Sign-in stopped")
    await nothingTried(page)
  })

  test("locked: without a saved login it asks for everything", async ({ page }) => {
    await open(page, { snapshot: empty({ state: "locked" }), login: null })
    await address(page).fill(LOGIN.host)
    await field(page, "Account email").pressSequentially(LOGIN.email)
    await expect(field(page, "Account email")).toBeFocused()
    await password(page).fill(SECRET)
    await page.keyboard.press("Enter")
    expect(await sent(page, "connect")).toEqual([{ ...LOGIN, password: SECRET }])
  })

  test("locked: the last reading is only for looking", async ({ page }) => {
    await open(page, { snapshot: away({ state: "locked" }), login: LOGIN })
    const before = await page.evaluate(() => window.__CALLS__.length)
    await button(page, "See the last reading").focus()
    await page.keyboard.press("Enter")
    await expect(nav(page)).toBeVisible()
    await expect(title(page)).toBeFocused()
    await expect(status(page)).toContainText("Sign-in stopped")
    expect(await page.evaluate(() => window.__CALLS__.length)).toBe(before)
    await page.getByRole("button", { name: "Enter password" }).click()
    await expect(password(page)).toBeFocused()
    await nothingTried(page)
  })

  test("a first sign-in that is refused leads to the locked page", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await address(page).fill(LOGIN.host)
    await field(page, "Account email").fill(LOGIN.email)
    await password(page).fill(SECRET)
    await page.keyboard.press("Enter")
    await emit(page, empty({ state: "locked" }))
    await expect(title(page)).toHaveText("Enter the password again")
    await expect(password(page)).toBeFocused()
    await expect(password(page)).toHaveValue("")
    await page.keyboard.press("Enter")
    expect(await calls(page, "connect")).toBe(1)
  })

  test("paused: resumes or disconnects", async ({ page }) => {
    await open(page, { snapshot: empty({ state: "paused" }), login: LOGIN })
    await expect(title(page)).toHaveText("Paused")
    await button(page, "Resume").click()
    expect(await calls(page, "resume_session")).toBe(1)
    await button(page, "Disconnect").click()
    expect(await calls(page, "disconnect")).toBe(1)
  })

  test("waiting: pauses, and offers no try before the time", async ({ page }) => {
    await open(page, { snapshot: empty({ state: "waiting", retry_at_unix: NOW + 42 }), login: LOGIN })
    await expect(title(page)).toHaveText("The TP-Link Deco app is using the Deco")
    await expect(main(page)).toContainText(/Trying again in 0:[34]\d\./)
    await expect(page.getByRole("button", { name: /^(Try|Resume|Connect$)/ })).toHaveCount(0)
    await button(page, "Pause").click()
    expect(await sent(page, "pause_session")).toEqual([{ background: false }])
  })

  test("unreachable: tries once for each press and never blames the password", async ({ page }) => {
    await open(page, { snapshot: empty({ state: "unreachable" }), login: LOGIN })
    await expect(title(page)).toHaveText("Can't reach your Deco")
    await expect(main(page)).toContainText(`Deco at ${LOGIN.host}`)
    await expect(main(page)).not.toContainText(/refused|rejected|password/)
    await button(page, "Try again").click()
    expect(await calls(page, "resume_session")).toBe(1)
    expect(await calls(page, "connect")).toBe(0)
    await button(page, "Change").click()
    await expect(address(page)).toBeFocused()
    await address(page).fill("192.168.68.2")
    await password(page).fill(SECRET)
    await page.keyboard.press("Enter")
    expect(await sent(page, "connect")).toEqual([{ ...LOGIN, host: "192.168.68.2", password: SECRET }])
    await emit(page, empty({ state: "unreachable" }, { host: "192.168.68.2" }))
    await expect(title(page)).toHaveText("Can't reach your Deco")
    await expect(main(page)).toContainText("Deco at 192.168.68.2")
  })

  test("a changed identity needs a second yes", async ({ page }) => {
    await open(page, { snapshot: away(KEYS), login: LOGIN })
    await expect(button(page, "Stay disconnected")).toBeFocused()
    await expect(page.locator("dl > div")).toContainText(["Known fingerprintSHA256:old", "New fingerprintSHA256:new"])
    await expect(page.getByRole("alert")).toContainText("No password was sent")
    await expect(password(page)).toHaveCount(0)
    const trust = button(page, "Trust this Deco")
    const asked = question(page, "Trust this Deco from now on?")
    await trust.click()
    await expect(asked.getByRole("button", { name: "Cancel" })).toBeFocused()
    await asked.getByRole("button", { name: "Cancel" }).click()
    await expect(trust).toBeFocused()
    expect(await calls(page, "trust_host_key")).toBe(0)
    await trust.click()
    // Another key arrives while the question is open. The answer is about the one that was shown.
    await emit(page, away({ ...KEYS, new_fingerprint: "SHA256:third" }))
    await asked.getByRole("button", { name: "Trust this Deco" }).click()
    expect(await sent(page, "trust_host_key")).toEqual([{ fingerprint: "SHA256:new" }])
    await button(page, "Stay disconnected").click()
    expect(await calls(page, "disconnect")).toBe(1)
    expect(await calls(page, "connect")).toBe(0)
  })

  test("trusting a Deco leads to the form and sends nothing else", async ({ page }) => {
    await open(page, { snapshot: away(KEYS), login: LOGIN })
    await button(page, "Trust this Deco").click()
    await question(page, "Trust this Deco from now on?").getByRole("button", { name: "Trust this Deco" }).click()
    await emit(page, signedOut())
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(title(page)).toBeFocused()
    await nothingTried(page)
  })

  test("a changed identity can be looked past, and reviewed again", async ({ page }) => {
    await open(page, { snapshot: away(KEYS), login: LOGIN })
    await button(page, "See the last reading").click()
    await page.getByRole("button", { name: "Review" }).click()
    await expect(button(page, "Stay disconnected")).toBeFocused()
    await nothingTried(page)
  })

  test("unsupported: leads to another address", async ({ page }) => {
    await open(page, { snapshot: away({ state: "unsupported" }), login: LOGIN })
    await button(page, "Try another address").click()
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect(address(page)).toHaveValue("")
    await expect(address(page)).toBeFocused()
  })
})

const IDENTITY = {
  state: "host_key_changed",
  old_fingerprint: "SHA256:uNiVztksCsDhcc0u9e8BrpJYjV2p6gyLWsZsGuo8Qnc",
  new_fingerprint: "SHA256:p2QAMXNIC1TJYWeIOttrVc98eGv9Lq0Zk2bJpqS7dFs",
} as const
const WAITING = { state: "waiting", retry_at_unix: NOW + 42 } as const
const PAGES: [string, UiSnapshot][] = [
  ["signed out", signedOut()],
  ["failed", { ...signedOut(), status: "failed", error: FAILED }],
  ["locked", away({ state: "locked" })],
  ["paused", empty({ state: "paused" })],
  ["waiting", empty(WAITING)],
  ["unreachable", empty({ state: "unreachable" })],
  ["identity", away(IDENTITY)],
  ["unsupported", empty({ state: "unsupported" })],
]
const WITH_DATA: [string, UiSnapshot][] = [
  ["connected", recordedSnapshot()],
  ["partial", recordedSnapshot({ sync_summary: "Could not read: UPnP." })],
  ["failed", recordedSnapshot({ status: "failed", error: FAILED })],
  ["paused", away({ state: "paused" })],
  ["waiting", away(WAITING)],
  ["unreachable", away({ state: "unreachable" })],
]

for (const appearance of ["light", "dark"]) {
  for (const [name, size] of [["computer", [960, 640]], ["phone", [390, 844]]] as const) {
    test(`every state is accessible on a ${name} in ${appearance}`, async ({ page }) => {
      test.slow()
      // What fades in has its contrast only at the end.
      await page.emulateMedia({ reducedMotion: "reduce" })
      await page.setViewportSize({ width: size[0], height: size[1] })
      await open(page, { snapshot: signedOut(), login: LOGIN, appearance, found: [{ ip: "192.168.68.1", model: "X55Pro" }] })
      for (const [, snapshot] of [...PAGES, ...WITH_DATA]) {
        await emit(page, snapshot)
        await expectAccessible(page)
      }
      await status(page).click()
      await panel(page).getByRole("button", { name: "Forget saved login" }).click()
      await expectAccessible(page)
      await emit(page, signedOut())
      await address(page).fill("")
      await button(page, "Connect").click()
      await page.getByRole("button", { name: "Toggle suggestions" }).click()
      await expect(page.getByRole("option")).toHaveCount(1)
      await expectAccessible(page)
      await page.keyboard.press("Escape")
      await emit(page, away(IDENTITY))
      await button(page, "Trust this Deco").click()
      await expect(question(page, "Trust this Deco from now on?")).toBeVisible()
      await expectAccessible(page)
    })
  }
}

for (const [width, height] of [
  [320, 568],
  [360, 640],
  [844, 390],
  [768, 1024],
]) {
  test.describe(`with a finger at ${width}x${height}`, () => {
    test.use({ viewport: { width, height }, hasTouch: true })

    test("every control is large enough and nothing scrolls sideways", async ({ page }) => {
      await open(page, { snapshot: signedOut(), login: LOGIN, found: [{ ip: "192.168.68.1", model: "N".repeat(32) }] })
      const check = async (name: string) => {
        // The list of addresses grows to its size while it opens.
        await expect.poll(() => smallTargets(page), name).toEqual([])
        await expect.poll(() => sideways(page), name).toBe(0)
      }
      for (const [name, snapshot] of [...PAGES, ...WITH_DATA]) {
        await emit(page, snapshot)
        await check(name)
        await main(page).evaluate((it) => it.scrollTo(0, it.scrollHeight))
        await check(`${name}, at the end`)
      }
      await status(page).tap()
      await check("panel")
      await panel(page).getByRole("button", { name: "Forget saved login" }).tap()
      await check("panel with a question")
      await emit(page, signedOut())
      expect(await password(page).evaluate((it) => getComputedStyle(it).fontSize)).toBe("16px")
      await page.getByRole("button", { name: "Toggle suggestions" }).tap()
      await expect(page.getByRole("option")).toBeVisible()
      // The list has the room that the keyboard would take.
      await expect(address(page)).not.toBeFocused()
      await check("list")
      await page.getByRole("option").tap()
      await expect(address(page)).toHaveValue("192.168.68.1")
    })
  })
}

test.describe("on a phone", () => {
  test.use({ viewport: { width: 360, height: 640 }, hasTouch: true })

  test("offers the pause that the page bar has no room for", async ({ page }) => {
    await connected(page)
    await status(page).tap()
    await panel(page).getByRole("button", { name: "Pause", exact: true }).tap()
    expect(await sent(page, "pause_session")).toEqual([{ background: false }])
  })

  test("the panel covers the page between the page bar and the menu", async ({ page }) => {
    await connected(page)
    await status(page).tap()
    const box = (await panel(page).boundingBox())!
    expect([box.x, box.width]).toEqual([0, 360])
  })

  test("a strip stands inside the page, with its button at full width", async ({ page }) => {
    await open(page, { snapshot: away({ state: "paused" }), login: LOGIN })
    const resume = main(page).getByRole("button", { name: "Resume" })
    expect((await resume.boundingBox())!.width).toBeGreaterThan(280)
  })
})

test.describe("Back on Android", () => {
  test.use({
    viewport: { width: 412, height: 915 },
    hasTouch: true,
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/140.0 Mobile Safari/537.36",
  })

  test("closes a list and a question before it leaves the app", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: LOGIN, found: [] })
    await page.getByRole("button", { name: "Toggle suggestions" }).tap()
    await expect(address(page)).toHaveAttribute("aria-expanded", "true")
    await pressBack(page)
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
    await button(page, "Forget saved login").tap()
    await expect(button(page, "Forget login")).toBeVisible()
    await pressBack(page)
    await expect(button(page, "Forget login")).toHaveCount(0)
    await expect(title(page)).toHaveText("Connect to your Deco")
    await expect.poll(() => pressBack(page)).toBe(false)
    expect(await calls(page, "forget_login")).toBe(0)
    expect(await calls(page, "connect")).toBe(0)
  })

  test("comes back from the log and About Deco to the link, with the typed address", async ({ page }) => {
    await open(page, { snapshot: { ...signedOut(), status: "failed", error: FAILED }, login: LOGIN })
    await address(page).fill("10.0.0.1")
    for (const link of ["Log", "About Deco"]) {
      await button(page, link).tap()
      await expect(title(page)).toHaveText(link)
      await pressBack(page)
      await expect(button(page, link)).toBeFocused()
      await expect(address(page)).toHaveValue("10.0.0.1")
    }
    expect(await calls(page, "connect")).toBe(0)
  })

  test("a question is gone with its page", async ({ page }) => {
    await open(page, { snapshot: empty(KEYS), login: LOGIN })
    await button(page, "Trust this Deco").tap()
    await emit(page, empty({ state: "paused" }))
    await expect.poll(() => pressBack(page)).toBe(false)
  })

  test("closes the question, then the panel", async ({ page }) => {
    await connected(page)
    await status(page).tap()
    await expect(panel(page).getByRole("heading", { name: "Connection" })).toBeFocused()
    await panel(page).getByRole("button", { name: "Forget saved login" }).tap()
    await pressBack(page)
    await expect(panel(page).getByRole("button", { name: "Forget saved login" })).toBeFocused()
    await pressBack(page)
    await expect(panel(page)).toHaveCount(0)
    await expect(status(page)).toBeFocused()
    await expect.poll(() => pressBack(page)).toBe(false)
  })
})
