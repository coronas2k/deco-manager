// The real server, a simulated router and several browser pages, on loopback.
// Attempts are counted at the router. Run it with `npm run test:server`.
import { type ChildProcess, spawn } from "node:child_process"
import { once } from "node:events"
import { createInterface } from "node:readline"
import { test as base, type BrowserContext, expect, type Page } from "@playwright/test"
import { main, SCREENS, show, title } from "./pages.ts"

const PROGRAM = process.env.DECO_TEST_SERVER ?? "target/debug/examples/simulated"

type Facts = { url: string; access: string; host: string; email: string; password: string }
type Counts = { attempts: number; sessions: number; requests: number }

class Server {
  facts!: Facts
  log = ""
  private readonly child: ChildProcess
  private readonly lines: AsyncIterator<string>

  private constructor(away: number) {
    this.child = spawn(PROGRAM, [String(away)], { stdio: ["pipe", "pipe", "pipe"] })
    this.child.stderr?.on("data", (text) => (this.log += text))
    this.lines = createInterface({ input: this.child.stdout as NodeJS.ReadableStream })[Symbol.asyncIterator]()
  }
  /** `away`: milliseconds from the last page to the end of the router session. */
  static async start(away: number): Promise<Server> {
    const server = new Server(away)
    server.facts = await server.next()
    return server
  }
  private async next<T>(): Promise<T> {
    const { value, done } = await this.lines.next()
    if (done) throw new Error(`The server ended: ${this.log}`)
    return JSON.parse(value) as T
  }
  private ask<T>(line: string): Promise<T> {
    this.child.stdin?.write(`${line}\n`)
    return this.next()
  }
  counts = () => this.ask<Counts>("counts")
  restart = async () => {
    await this.ask("restart")
  }
  /** As Docker and systemd stop it. The answer is what the router saw at the end. */
  async terminate(): Promise<{ counts: Counts; code: number | null; ms: number }> {
    const started = Date.now()
    const exit = once(this.child, "exit")
    this.child.kill("SIGTERM")
    const counts = await this.next<Counts>()
    const [code] = await exit
    return { counts, code, ms: Date.now() - started }
  }
  async end(): Promise<void> {
    if (this.child.exitCode !== null) return
    const exit = once(this.child, "exit")
    this.child.kill("SIGTERM")
    await exit
  }
}

const test = base.extend<{ away: number; server: Server; quiet: void }>({
  away: [60_000, { option: true }],
  server: async ({ away }, use) => {
    const server = await Server.start(away)
    await use(server)
    await server.end()
    for (const secret of [server.facts.access, server.facts.password, server.facts.email]) {
      expect(server.log).not.toContain(secret)
    }
  },
  /** Nothing from elsewhere, nothing blocked, no error in any page. */
  quiet: [
    async ({ context, server }, use) => {
      const problems: string[] = []
      context.on("request", (request) => {
        if (new URL(request.url()).origin !== server.facts.url) problems.push(request.url())
      })
      context.on("weberror", (error) => problems.push(String(error.error())))
      context.on("console", (message) => {
        if (message.text().includes("Content Security Policy")) problems.push(message.text())
      })
      await use()
      expect(problems).toEqual([])
    },
    { auto: true },
  ],
})

const status = (page: Page) => page.getByTestId("connection-status")

async function signIn(page: Page, server: Server): Promise<void> {
  await page.goto(server.facts.url)
  await page.getByLabel("Access password", { exact: true }).fill(server.facts.access)
  await page.keyboard.press("Enter")
  await expect(page.getByRole("navigation", { name: "Main" })).toBeVisible()
}

async function fillLogin(page: Page, server: Server, password = server.facts.password): Promise<void> {
  await show(page, "Connection")
  await page.getByRole("combobox", { name: "Deco address" }).fill(server.facts.host)
  await page.getByLabel("Account email").fill(server.facts.email)
  await page.getByLabel("Account password").fill(password)
}

const connect = (page: Page) => page.getByRole("button", { name: "Connect", exact: true }).click()

/** One page that is signed in to the server and connected the Deco. */
async function connected(page: Page, server: Server): Promise<void> {
  await signIn(page, server)
  await fillLogin(page, server)
  await connect(page)
  await expect(status(page)).toContainText("Connected")
}

/** Another tab of the same browser, which is signed in already. */
async function secondTab(context: BrowserContext, server: Server): Promise<Page> {
  const page = await context.newPage()
  await page.goto(server.facts.url)
  return page
}

/** Headless browsers never hide a page by themselves. */
const turn = (page: Page, state: "hidden" | "visible") =>
  page.evaluate((it) => {
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => it })
    document.dispatchEvent(new Event("visibilitychange"))
  }, state)

test("two browsers show the same data on all ten screens, with one attempt", async ({ page, browser, server }) => {
  test.slow()
  await connected(page, server)
  const elsewhere = await browser.newContext()
  const other = await elsewhere.newPage()
  await signIn(other, server)
  await expect(status(other)).toContainText("Connected")
  for (const name of SCREENS) {
    await show(page, name)
    await show(other, name)
    const text = await main(page).innerText()
    expect(text.trim(), name).not.toBe("")
    // A refresh between the two changes the time.
    await expect.poll(async () => (await main(other).innerText()) === (await main(page).innerText()), name).toBe(true)
  }
  expect((await server.counts()).attempts).toBe(1)
  await elsewhere.close()
})

test("reloading and a second tab add no attempt and no second session", async ({ page, context, server }) => {
  await connected(page, server)
  const tab = await secondTab(context, server)
  await expect(status(tab)).toContainText("Connected")
  for (const it of [page, tab, page]) {
    await it.reload()
    await expect(status(it)).toContainText("Connected")
  }
  await tab.close()
  expect(await server.counts()).toMatchObject({ attempts: 1, sessions: 1 })
})

test("two people who press Connect at once make one attempt", async ({ page, browser, server }) => {
  const elsewhere = await browser.newContext()
  const other = await elsewhere.newPage()
  await signIn(page, server)
  await signIn(other, server)
  await fillLogin(page, server)
  await fillLogin(other, server)
  await Promise.all([connect(page), connect(other)])
  for (const it of [page, other]) await expect(status(it)).toContainText("Connected")
  expect((await server.counts()).attempts).toBe(1)
  await elsewhere.close()
})

test("a wrong password locks every page, also after a restart", async ({ page, context, server }) => {
  await signIn(page, server)
  await fillLogin(page, server, "not the password")
  await connect(page)
  await expect(status(page)).toContainText("Sign-in stopped")
  const tab = await secondTab(context, server)
  await expect(status(tab)).toContainText("Sign-in stopped")

  await server.restart()
  // A restart signs everybody out, but the lock stays.
  for (const it of [page, tab]) await expect(title(it)).toHaveText("Sign in to this server")
  await signIn(page, server)
  for (const it of [page, tab]) {
    await it.reload()
    await expect(status(it)).toContainText("Sign-in stopped")
  }
  expect((await server.counts()).attempts).toBe(1)

  await fillLogin(tab, server)
  await connect(tab)
  for (const it of [page, tab]) await expect(status(it)).toContainText("Connected")
  expect((await server.counts()).attempts).toBe(2)
})

test.describe("when pages leave", () => {
  test.use({ away: 1500 })

  test("the session ends after the last one, and the next one reconnects once", async ({ page, context, server }) => {
    await connected(page, server)
    const tab = await secondTab(context, server)
    await expect(status(tab)).toContainText("Connected")

    // One page is enough.
    await turn(page, "hidden")
    await page.waitForTimeout(3000)
    expect(await server.counts()).toMatchObject({ attempts: 1, sessions: 1 })

    await tab.close()
    await expect.poll(async () => (await server.counts()).sessions).toBe(0)
    const { requests } = await server.counts()
    await page.waitForTimeout(1000)
    expect(await server.counts()).toMatchObject({ attempts: 1, sessions: 0, requests })

    const again = await secondTab(context, server)
    await turn(page, "visible")
    for (const it of [page, again]) await expect(status(it)).toContainText("Connected")
    await expect.poll(async () => (await server.counts()).sessions).toBe(1)
    expect((await server.counts()).attempts).toBe(2)
  })

  test("a page that comes back never opens a lock", async ({ page, server }) => {
    await signIn(page, server)
    await fillLogin(page, server, "not the password")
    await connect(page)
    await expect(status(page)).toContainText("Sign-in stopped")
    await turn(page, "hidden")
    await page.waitForTimeout(2500)
    await turn(page, "visible")
    await page.reload()
    await expect(status(page)).toContainText("Sign-in stopped")
    await page.waitForTimeout(1000)
    expect((await server.counts()).attempts).toBe(1)
  })
})

test("a stop signal frees the router, and the page says that the server is gone", async ({ page, server }) => {
  await connected(page, server)
  const { counts, code, ms } = await server.terminate()
  expect(counts).toMatchObject({ attempts: 1, sessions: 0 })
  expect(code).toBe(0)
  expect(ms).toBeLessThan(5000)
  await expect(status(page)).toContainText("Server not reachable")
  await expect(page.getByText("This page tries again by itself.")).toBeVisible()
})

test("signing out closes the page to this browser, not the session", async ({ page, context, browser, server }) => {
  await connected(page, server)
  const elsewhere = await browser.newContext()
  const other = await elsewhere.newPage()
  await signIn(other, server)
  const tab = await secondTab(context, server)
  await expect(status(tab)).toContainText("Connected")
  await show(page, "Connection")
  await page.getByRole("button", { name: "Sign out of this server" }).click()
  // The other tab has the same sign-in.
  for (const it of [page, tab]) await expect(title(it)).toHaveText("Sign in to this server")
  await expect(status(other)).toContainText("Connected")
  await page.reload()
  await expect(title(page)).toHaveText("Sign in to this server")
  expect(await server.counts()).toMatchObject({ attempts: 1, sessions: 1 })
  await elsewhere.close()
})

test("the cookie is out of reach of scripts, and nothing secret stays in the page", async ({ page, context, server }) => {
  await connected(page, server)
  const [cookie, ...others] = await context.cookies()
  expect(others).toEqual([])
  expect(cookie).toMatchObject({ httpOnly: true, sameSite: "Strict" })
  const seen = await page.evaluate(() => [document.cookie, JSON.stringify({ ...localStorage, ...sessionStorage })].join())
  const all = seen + (await page.content())
  for (const secret of [cookie?.value ?? "", server.facts.access, server.facts.password]) {
    expect(secret).not.toBe("")
    expect(all).not.toContain(secret)
  }
})

test("a wrong access password is refused, and guessing gets slow", async ({ page, server }) => {
  await page.goto(server.facts.url)
  const field = page.getByLabel("Access password", { exact: true })
  for (let i = 0; i < 12; i++) {
    await field.fill(`guess ${i}`)
    await page.keyboard.press("Enter")
    await expect(field).toHaveAttribute("aria-invalid", "true")
    await expect(page.getByRole("button", { name: "Sign in" })).toBeEnabled()
    if (await page.getByText(/Try again in/).isVisible()) break
  }
  await expect(page.getByText(/Try again in/)).toBeVisible()
  await expect(title(page)).toHaveText("Sign in to this server")
})
