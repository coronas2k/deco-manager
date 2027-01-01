import type { Page } from "@playwright/test"
import type { UiConnection } from "../../src/bindings/UiConnection.ts"
import type { UiSnapshot } from "../../src/bindings/UiSnapshot.ts"
import {
  away,
  calls,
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
  smallTargets,
  test,
} from "../fixtures.ts"

const title = (page: Page) => page.getByRole("heading", { level: 1 })
const nav = (page: Page) => page.getByRole("navigation", { name: "Main" })
const status = (page: Page) => page.getByTestId("connection-status")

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
      "The Deco refused the email or password. Nothing will be tried again until you enter the password, because repeated attempts can lock the account.",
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
    buttons: ["Pause"],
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
    expect(await calls(page, "resume_session")).toBe(1)
    await emit(page, recordedSnapshot({ status: "connecting" }))
    await expect(status(page)).toContainText("Connecting")
  })

  test("shows the sentence of a refused step", async ({ page }) => {
    const refuse = { pause_session: "Not connected to a Deco." }
    await open(page, { snapshot: away({ state: "waiting", retry_at_unix: NOW + 42 }), login: LOGIN, refuse })
    await page.getByRole("status").getByRole("button", { name: "Pause" }).click()
    await expect(page.getByRole("alert")).toContainText(refuse.pause_session)
    // The state is reported again, before or after the refusal.
    await emit(page, away({ state: "waiting", retry_at_unix: NOW + 42 }))
    await expect(page.getByRole("alert")).toContainText(refuse.pause_session)
    await emit(page, recordedSnapshot())
    await expect(page.getByRole("alert")).toHaveText("")
  })

  test("says why the sign-in stopped, also when nobody refused the password", async ({ page }) => {
    const error = "The connection ended before the Deco answered the sign-in. It may count as a failed one."
    await open(page, { snapshot: away({ state: "locked" }, { error }), login: LOGIN })
    await expect(page.getByRole("alert")).toContainText(`${error} Nothing will be tried again`)
    await expect(page.getByRole("alert")).not.toContainText("refused")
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
  await open(page, { snapshot: recordedSnapshot(), login: LOGIN })
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "hidden", configurable: true })
    document.dispatchEvent(new Event("visibilitychange"))
  })
  await page.clock.runFor(60_000)
  for (const cmd of ["pause_session", "pull"]) expect(await calls(page, cmd)).toBe(0)
})

const field = (page: Page, name: string) => page.getByRole("textbox", { name })
const address = (page: Page) => page.getByRole("combobox", { name: "Deco address" })
const password = (page: Page) => page.getByLabel("Account password", { exact: true })
const button = (page: Page, name: string) => page.locator("#content").getByRole("button", { name, exact: true })
const SECRET = "correct horse"

async function openConnection(page: Page, snapshot = recordedSnapshot(), login: typeof LOGIN | null = LOGIN) {
  await open(page, { snapshot, login })
  await nav(page).getByRole("button", { name: /^Connection/ }).click()
}

test.describe("signing in", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("asks for everything that is missing and sends nothing", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await expect(title(page)).toHaveText("Connection")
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
    await page.keyboard.press("Enter")
    expect(await sent(page, "connect")).toEqual([
      { host: "192.168.68.1", email: "home@example.com", password: SECRET },
    ])
    await expect(password(page)).toHaveValue("")
    await expect(button(page, "Connecting…")).toHaveAttribute("aria-disabled", "true")
    await expect(password(page)).toHaveAttribute("readonly", "")
    await button(page, "Connecting…").click({ force: true })
    expect(await calls(page, "connect")).toBe(1)
    const traces = await page.evaluate(() => {
      const values = [...document.querySelectorAll("input")].map((it) => it.value)
      return JSON.stringify([document.documentElement.outerHTML, values, { ...localStorage }, { ...sessionStorage }, location.href])
    })
    expect(traces).not.toContain(SECRET)
    expect(heard.join()).not.toContain(SECRET)
    await emit(page, recordedSnapshot())
    await expect(title(page)).toHaveText("Overview")
  })

  test("keeps the address and email, not the password, after a failure", async ({ page }) => {
    await open(page, { snapshot: signedOut() })
    await address(page).fill("192.168.68.1")
    await field(page, "Account email").fill("home@example.com")
    await password(page).fill(SECRET)
    await button(page, "Connect").click()
    await emit(page, { ...signedOut(), status: "failed", error: "The Deco did not answer." })
    await expect(page.getByRole("alert")).toContainText("The Deco did not answer.")
    await expect(address(page)).toHaveValue("192.168.68.1")
    await expect(field(page, "Account email")).toHaveValue("home@example.com")
    await expect(password(page)).toHaveValue("")
  })

  test("takes a blank password only for the saved login", async ({ page }) => {
    await openConnection(page, signedOut())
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
  })

  test("says when this device cannot save the password", async ({ page }) => {
    const snapshot = recordedSnapshot()
    snapshot.connection.login_not_saved = true
    await openConnection(page, snapshot, null)
    await expect(page.locator("#content")).toContainText("Not saved")
    await expect(page.locator("#content")).toContainText("This device cannot save the password. You will need it again next time.")
  })
})

test.describe("finding a Deco", () => {
  test.use({ viewport: { width: 960, height: 640 } })
  const FOUND = [
    { ip: "192.168.68.1", model: "X55Pro" },
    { ip: "192.168.68.9", model: "" },
  ]
  const status = (page: Page, text: string) => page.locator("form").getByRole("status").filter({ hasText: text })

  test("picks one with the keyboard", async ({ page }) => {
    await open(page, { snapshot: signedOut(), found: FOUND })
    await address(page).focus()
    await page.keyboard.press("ArrowDown")
    await expect(address(page)).toHaveAttribute("aria-expanded", "true")
    await expect(status(page, "2 Decos found")).toHaveCount(1)
    await expect(page.getByRole("option")).toHaveText(["192.168.68.1X55Pro", "192.168.68.9"])
    await page.keyboard.press("ArrowDown")
    await page.keyboard.press("ArrowDown")
    await expect(page.getByRole("option").nth(1)).toHaveAttribute("aria-selected", "true")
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
    await expect(status(page, "Looking for Decos…")).toHaveCount(1)
    await page.keyboard.type("10.0.0.1")
    await page.keyboard.press("Escape")
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
    await expect(address(page)).toHaveValue("10.0.0.1")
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
      await expect(status(page, text)).toHaveCount(1)
      await expect(page.locator("form").getByText(text).last()).toBeVisible()
      await page.getByRole("button", { name: "Search again" }).click()
      await expect.poll(() => calls(page, "discover")).toBe(2)
    })
  }
})

test.describe("the connected screen", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("shows the session and disconnects without asking", async ({ page }) => {
    await openConnection(page)
    await expect(page.getByRole("heading", { name: "Connected to 192.168.68.1" })).toBeVisible()
    await expect(page.locator("dl")).toContainText("home@example.com")
    await expect(page.locator("dl")).toContainText("18:30:00")
    await button(page, "Disconnect").click()
    expect(await calls(page, "disconnect")).toBe(1)
    expect(await calls(page, "forget_login")).toBe(0)
    await expect(address(page)).toHaveValue(LOGIN.host)
    await expect(page.getByText("Saved on this device. Leave the password blank to use it.")).toBeVisible()
    await expect(title(page)).toBeFocused()
    await nav(page).getByRole("button", { name: "Overview" }).click()
    await expect(page.getByText("Not connected")).toBeVisible()
  })

  test("forgets the login only after a second yes", async ({ page }) => {
    await openConnection(page)
    const forget = button(page, "Forget saved login")
    const dialog = page.getByRole("alertdialog", { name: "Forget the saved login?" })
    await forget.click()
    await expect(dialog).toContainText("The address, email and password are removed from this device.")
    await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused()
    await page.keyboard.press("Enter")
    await expect(dialog).toHaveCount(0)
    await expect(forget).toBeFocused()
    await forget.click()
    await page.keyboard.press("Escape")
    await expect(dialog).toHaveCount(0)
    expect(await calls(page, "forget_login")).toBe(0)
    await forget.click()
    await dialog.getByRole("button", { name: "Forget login" }).click()
    expect(await calls(page, "forget_login")).toBe(1)
    await expect(forget).toHaveCount(0)
    await expect(page.locator("dl")).toContainText("Not saved")
    await expect(title(page)).toBeFocused()
  })

  test("stops and starts the automatic refresh, also after a restart", async ({ page }) => {
    await openConnection(page)
    await page.getByRole("radio", { name: "Off" }).check()
    await page.clock.runFor(60_000)
    expect(await calls(page, "pull")).toBe(0)
    expect(await page.evaluate(() => localStorage.getItem("deco-auto-refresh"))).toBe("off")
    await page.getByRole("radio", { name: "On (30 s)" }).check()
    await page.clock.runFor(15_000)
    expect(await calls(page, "pull")).toBe(1)
  })

  test("lists the calls, the newest first", async ({ page }) => {
    const log = [1, 2, 3, 4].map((i) => ({ when: `18:29:0${i}`, endpoint: `0x400${i}`, note: `Note ${i}`, ok: i !== 2 }))
    await openConnection(page, recordedSnapshot({ log }))
    const toggle = page.getByRole("button", { name: /^TMP call log/ })
    await expect(toggle).toHaveText("TMP call log 3 ok · 1 failed")
    await expect(toggle).toHaveAttribute("aria-expanded", "false")
    await toggle.click()
    const lines = page.getByRole("table").locator("tbody tr")
    await expect(lines.locator("td:first-child")).toHaveText(["18:29:04", "18:29:03", "18:29:02", "18:29:01"])
    await expect(lines.nth(2)).toContainText("error")
    await expect(lines.nth(0)).toContainText("ok")
    await page.evaluate(() =>
      Object.defineProperty(navigator, "clipboard", {
        value: { writeText: async (text: string) => void Object.assign(window, { copied: text }) },
      }),
    )
    await page.getByRole("button", { name: "Copy log" }).click()
    await expect(page.getByText("Copied")).toBeVisible()
    const copied = await page.evaluate(() => (window as unknown as { copied: string }).copied)
    expect(copied.split("\n")[2]).toBe("18:29:02\t0x4002\tNote 2\terror")
    await nav(page).getByRole("button", { name: "Overview" }).click()
    await nav(page).getByRole("button", { name: "Connection" }).click()
    await expect(toggle).toHaveAttribute("aria-expanded", "true")
    await emit(page, recordedSnapshot({ log: [] }))
    await expect(toggle).toHaveText("TMP call log No calls yet")
    await expect(page.getByText("No TMP calls recorded yet.")).toBeVisible()
  })
})

test.describe("what each state offers", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("locked: wants the password again, and no blank one", async ({ page }) => {
    await open(page, { snapshot: away({ state: "locked" }), login: LOGIN })
    await page.getByRole("button", { name: "Enter password" }).click()
    await expect(password(page)).toBeFocused()
    await expect(page.getByText("Enter the password again. Nothing is sent until you press Connect.")).toBeVisible()
    await expect(address(page)).toHaveValue(LOGIN.host)
    await expect(page.getByText("Leave the password blank")).toHaveCount(0)
    await page.keyboard.press("Enter")
    await expect(password(page)).toHaveAccessibleDescription("Enter the account password.")
    expect(await calls(page, "connect")).toBe(0)
    await password(page).fill(SECRET)
    await page.keyboard.press("Enter")
    expect(await sent(page, "connect")).toEqual([{ ...LOGIN, password: SECRET }])
    await emit(page, away({ state: "locked" }))
    await expect(password(page)).toHaveValue("")
    await page.clock.runFor(3_600_000)
    expect(await calls(page, "connect")).toBe(1)
  })

  test("paused: resumes or disconnects", async ({ page }) => {
    await openConnection(page, away({ state: "paused" }))
    await expect(page.getByRole("heading", { name: "Paused" })).toBeVisible()
    await button(page, "Resume").click()
    expect(await calls(page, "resume_session")).toBe(1)
    await expect(button(page, "Disconnect")).toHaveCount(1)
  })

  test("waiting: pauses, and offers no try before the time", async ({ page }) => {
    await openConnection(page, away({ state: "waiting", retry_at_unix: NOW + 42 }))
    await expect(page.locator("section").filter({ hasText: "Waiting" })).toContainText(
      "The TP-Link Deco app is using the Deco. Trying again in 0:42.",
    )
    await expect(page.getByRole("button", { name: /^(Try|Resume|Connect$)/ })).toHaveCount(0)
    await button(page, "Pause").click()
    expect(await sent(page, "pause_session")).toEqual([{ background: false }])
  })

  test("unreachable: keeps the form and never blames the password", async ({ page }) => {
    await openConnection(page, away({ state: "unreachable" }))
    await expect(page.locator("#content")).toContainText("Can't reach your Deco at 192.168.68.1.")
    await expect(page.locator("#content")).not.toContainText("rejected")
    await button(page, "Try again").click()
    expect(await sent(page, "connect")).toEqual([{ ...LOGIN, password: null }])
  })

  test("a changed identity needs a second yes", async ({ page }) => {
    const connection = { state: "host_key_changed", old_fingerprint: "SHA256:old", new_fingerprint: "SHA256:new" } as const
    await open(page, { snapshot: away(connection), login: LOGIN })
    await page.getByRole("button", { name: "Review" }).click()
    await expect(button(page, "Stay disconnected")).toBeFocused()
    await expect(page.locator("dl > div")).toContainText(["Known fingerprintSHA256:old", "New fingerprintSHA256:new"])
    await expect(page.locator("#content")).toContainText("No password was sent.")
    await expect(password(page)).toHaveCount(0)
    const trust = page.locator("section").getByRole("button", { name: "Trust this Deco" }).first()
    const dialog = page.getByRole("alertdialog", { name: "Trust this Deco from now on?" })
    await trust.click()
    await dialog.getByRole("button", { name: "Cancel" }).click()
    expect(await calls(page, "trust_host_key")).toBe(0)
    await trust.click()
    // Another key arrives while the question is open. The answer is about the one that was shown.
    await emit(page, away({ ...connection, new_fingerprint: "SHA256:third" }))
    await dialog.getByRole("button", { name: "Trust this Deco" }).click()
    expect(await sent(page, "trust_host_key")).toEqual([{ fingerprint: "SHA256:new" }])
    await button(page, "Stay disconnected").click()
    expect(await calls(page, "disconnect")).toBe(1)
    expect(await calls(page, "connect")).toBe(0)
  })

  test("unsupported: leads to another address", async ({ page }) => {
    await openConnection(page, away({ state: "unsupported" }))
    await expect(page.locator("#content")).toContainText("This Deco accepts only a TLS connection, which this app cannot use yet.")
    await button(page, "Try another address").click()
    await expect(address(page)).toHaveValue("")
    await expect(address(page)).toBeFocused()
  })
})

const IDENTITY = {
  state: "host_key_changed",
  old_fingerprint: "SHA256:uNiVztksCsDhcc0u9e8BrpJYjV2p6gyLWsZsGuo8Qnc",
  new_fingerprint: "SHA256:p2QAMXNIC1TJYWeIOttrVc98eGv9Lq0Zk2bJpqS7dFs",
} as const
const LOOKS: [string, UiSnapshot][] = [
  ["signed out", signedOut()],
  ["connected", recordedSnapshot()],
  ["locked", away({ state: "locked" })],
  ["paused", away({ state: "paused" })],
  ["waiting", away({ state: "waiting", retry_at_unix: NOW + 42 })],
  ["unreachable", away({ state: "unreachable" })],
  ["identity", away(IDENTITY)],
  ["unsupported", away({ state: "unsupported" })],
]

for (const appearance of ["light", "dark"]) {
  for (const [name, size] of [["computer", [960, 640]], ["phone", [390, 844]]] as const) {
    test(`every state is accessible on a ${name} in ${appearance}`, async ({ page }) => {
      test.slow()
      await page.setViewportSize({ width: size[0], height: size[1] })
      await open(page, { snapshot: signedOut(), appearance, found: [{ ip: "192.168.68.1", model: "X55Pro" }] })
      for (const [, snapshot] of LOOKS) {
        await emit(page, snapshot)
        await expectAccessible(page)
      }
      await emit(page, signedOut())
      await button(page, "Connect").click()
      await page.getByRole("button", { name: "Toggle suggestions" }).click()
      await expect(page.getByRole("option")).toHaveCount(1)
      await expectAccessible(page)
      await page.keyboard.press("Escape")
      await page.getByRole("button", { name: /^TMP call log/ }).click()
      await emit(page, away(IDENTITY))
      await button(page, "Trust this Deco").click()
      await expect(page.getByRole("alertdialog")).toBeVisible()
      await expectAccessible(page)
    })
  }
}

test.describe("with a finger", () => {
  test.use({ viewport: { width: 360, height: 640 }, hasTouch: true })

  test("every control is large enough and nothing scrolls sideways", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: LOGIN, found: [{ ip: "192.168.68.1", model: "N".repeat(32) }] })
    await page.getByRole("button", { name: /^More/ }).tap()
    await page.getByRole("main").getByRole("button", { name: /^Connection/ }).tap()
    await page.getByRole("button", { name: /^TMP call log/ }).tap()
    for (const [name, snapshot] of LOOKS) {
      await emit(page, snapshot)
      expect(await smallTargets(page), name).toEqual([])
      expect(await page.locator("#content").evaluate((it) => it.scrollWidth - it.clientWidth), name).toBe(0)
    }
    await emit(page, signedOut())
    expect(await password(page).evaluate((it) => getComputedStyle(it).fontSize)).toBe("16px")
    await page.getByRole("button", { name: "Toggle suggestions" }).tap()
    // The list has the room that the keyboard would take.
    await expect(address(page)).not.toBeFocused()
    expect(await smallTargets(page)).toEqual([])
    await page.getByRole("option").tap()
    await expect(address(page)).toHaveValue("192.168.68.1")
  })

  test("offers the pause that the page bar has no room for", async ({ page }) => {
    await open(page, { snapshot: recordedSnapshot(), login: LOGIN })
    await page.getByRole("button", { name: /^More/ }).tap()
    await page.getByRole("main").getByRole("button", { name: /^Connection/ }).tap()
    await page.getByRole("button", { name: "Pause and let the TP-Link Deco app connect" }).tap()
    expect(await sent(page, "pause_session")).toEqual([{ background: false }])
  })
})

test.describe("Back on Android", () => {
  test.use({
    viewport: { width: 412, height: 915 },
    hasTouch: true,
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/140.0 Mobile Safari/537.36",
  })

  test("closes a list and a dialog before it leaves the screen", async ({ page }) => {
    await open(page, { snapshot: signedOut(), login: LOGIN, found: [] })
    await page.getByRole("button", { name: /^More/ }).tap()
    await page.getByRole("main").getByRole("button", { name: /^Connection/ }).tap()
    await page.getByRole("button", { name: "Toggle suggestions" }).tap()
    await expect(address(page)).toHaveAttribute("aria-expanded", "true")
    await pressBack(page)
    await expect(address(page)).toHaveAttribute("aria-expanded", "false")
    await button(page, "Forget saved login").tap()
    await expect(page.getByRole("alertdialog")).toBeVisible()
    await pressBack(page)
    await expect(page.getByRole("alertdialog")).toHaveCount(0)
    await expect(title(page)).toHaveText("Connection")
    await pressBack(page)
    await expect(title(page)).toHaveText("More")
    await pressBack(page)
    await expect(title(page)).toHaveText("Overview")
    await expect.poll(() => pressBack(page)).toBe(false)
    expect(await calls(page, "forget_login")).toBe(0)
  })
})
