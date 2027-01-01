// The real server, a simulated router and several browser pages, on loopback.
// Attempts are counted at the router. Run it with `npm run test:server`.
import { type ChildProcess, spawn } from "node:child_process"
import { once } from "node:events"
import { createInterface } from "node:readline"
import { test as base, type BrowserContext, errors, expect, type Page } from "@playwright/test"
import { main, PAGES, show, status } from "./pages.ts"

const PROGRAM = process.env.DECO_TEST_SERVER ?? "target/debug/examples/simulated"

type Facts = { url: string; host: string; email: string; password: string }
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
    for (const secret of [server.facts.password, server.facts.email]) {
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
      // The stand-ins of the other tests take any request. Only here it meets the real server.
      context.on("response", (response) => {
        if (response.status() === 400) problems.push(`${response.url()} was not understood`)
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

/**
 * Playwright's WebKit now and then stops for good after it received a page with the
 * header `Cross-Origin-Opener-Policy`, whoever sends it. No script of the page ran
 * then, so opening it once more hides nothing from the counts. The report says so.
 */
async function open(page: Page, server: Server): Promise<void> {
  const webkit = page.context().browser()?.browserType().name() === "webkit"
  try {
    await page.goto(server.facts.url, webkit ? { timeout: 8000 } : {})
  } catch (error) {
    if (!webkit || !(error instanceof errors.TimeoutError)) throw error
    test.info().annotations.push({ type: "WebKit stopped", description: "The page was opened once more." })
    test.setTimeout(test.info().timeout + 8000)
    await page.goto(server.facts.url)
  }
}

/** The address leads straight to the app, without a sign-in to the server. */
async function visit(page: Page, server: Server): Promise<void> {
  await open(page, server)
  await expect(main(page).getByRole("heading", { level: 1 })).toBeVisible()
}

async function fillLogin(page: Page, server: Server, password = server.facts.password): Promise<void> {
  // A locked page with a known account asks for the password alone.
  const known = await page.getByRole("button", { name: "Change", exact: true }).isVisible()
  if (known) {
    await expect(main(page)).toContainText(server.facts.email)
  } else {
    await page.getByRole("combobox", { name: "Deco address" }).fill(server.facts.host)
    await page.getByLabel("Account email").fill(server.facts.email)
  }
  await passwordField(page).fill(password)
}

const passwordField = (page: Page) => page.getByLabel("Account password", { exact: true })

const connectButton = (page: Page) => page.getByRole("button", { name: "Connect", exact: true })
const connect = (page: Page) => connectButton(page).click()

/** One page that connected the Deco. */
async function connected(page: Page, server: Server): Promise<void> {
  await visit(page, server)
  await fillLogin(page, server)
  await connect(page)
  await expect(status(page)).toContainText("Connected")
}

/** Another tab of the same browser. */
async function secondTab(context: BrowserContext, server: Server): Promise<Page> {
  const page = await context.newPage()
  await open(page, server)
  return page
}

test("Refresh reaches the server", async ({ page, server }) => {
  await connected(page, server)
  const answer = page.waitForResponse("**/api/pull")
  await page.getByRole("button", { name: "Refresh data now" }).click()
  expect((await answer).status()).toBe(200)
  expect((await server.counts()).attempts).toBe(1)
})

test("one press on one page switches night mode for all of them", async ({ page, context, server }) => {
  await connected(page, server)
  const other = await secondTab(context, server)
  for (const it of [page, other]) await show(it, "Settings")
  const nightMode = (it: Page) => it.getByRole("switch", { name: "Night mode for the lights" })
  await expect(nightMode(other)).toBeChecked()
  await nightMode(page).click()
  await expect(main(page)).toContainText("Off, confirmed by the Deco")
  await expect(nightMode(page)).not.toBeChecked()
  await expect(nightMode(other)).not.toBeChecked()
  await nightMode(other).click()
  await expect(main(other)).toContainText("On, confirmed by the Deco")
  await expect(nightMode(page)).toBeChecked()
  expect((await server.counts()).attempts).toBe(1)
})

/** Headless browsers never hide a page by themselves. */
const turn = (page: Page, state: "hidden" | "visible") =>
  page.evaluate((it) => {
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => it })
    document.dispatchEvent(new Event("visibilitychange"))
  }, state)

test("two browsers show the same data on all pages, with one attempt", async ({ page, browser, server }) => {
  test.slow()
  await connected(page, server)
  const elsewhere = await browser.newContext()
  const other = await elsewhere.newPage()
  await visit(other, server)
  await expect(status(other)).toContainText("Connected")
  for (const name of PAGES) {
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
  await visit(page, server)
  await visit(other, server)
  await fillLogin(page, server)
  await fillLogin(other, server)
  for (const it of [page, other]) await expect(connectButton(it)).toBeEnabled()
  const buttons = await Promise.all([page, other].map((it) => connectButton(it).elementHandle()))
  // Not `click()`: it waits for a button that the other press has already disabled or removed.
  await Promise.all(buttons.map((button) => button?.evaluate((it) => (it as HTMLButtonElement).click())))
  for (const it of [page, other]) await expect(status(it)).toContainText("Connected")
  expect((await server.counts()).attempts).toBe(1)
  await elsewhere.close()
})

test("a wrong password locks every page, also after a restart", async ({ page, context, server }) => {
  await visit(page, server)
  await fillLogin(page, server, "not the password")
  await connect(page)
  await expect(status(page)).toContainText("Sign-in stopped")
  const tab = await secondTab(context, server)
  await expect(status(tab)).toContainText("Sign-in stopped")

  await server.restart()
  // The pages come back by themselves, and the lock is still there.
  await expect(page.getByText("This page tries again by itself.")).toHaveCount(0)
  for (const it of [page, tab]) {
    await expect(status(it)).toContainText("Sign-in stopped")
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
    await visit(page, server)
    await fillLogin(page, server, "not the password")
    await connect(page)
    await expect(status(page)).toContainText("Sign-in stopped")
    await turn(page, "hidden")
    await page.waitForTimeout(2500)
    // WebKit calls it an error when the reload cancels a stream that is just opening.
    const stream = page.waitForResponse("**/api/snapshots")
    await turn(page, "visible")
    await stream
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

test("nothing secret stays in the page, and there is no cookie", async ({ page, context, server }) => {
  await connected(page, server)
  expect(await context.cookies()).toEqual([])
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage, ...sessionStorage }))
  expect(stored + (await page.content())).not.toContain(server.facts.password)
})

test("a page from elsewhere can neither read nor send anything", async ({ page, browser, server }) => {
  await connected(page, server)
  const before = await server.counts()
  // An empty page has an origin of its own. Browsers report what they block as errors, so it is apart.
  const elsewhere = await browser.newContext()
  const evil = await elsewhere.newPage()
  await evil.goto("about:blank")
  const got = await evil.evaluate(async (url) => {
    const read = async (path: string, init?: RequestInit) => {
      try {
        return (await fetch(url + path, init)).status
      } catch {
        return "blocked"
      }
    }
    const stream = await new Promise((resolve) => {
      const source = new EventSource(`${url}/api/snapshots`)
      source.onmessage = () => resolve("read")
      source.onerror = () => resolve("blocked")
    })
    const json = { "Content-Type": "application/json" }
    return [
      stream,
      await read("/api/snapshots"),
      await read("/api/current_snapshot", { method: "POST", headers: json, body: "{}" }),
      // These go out without a question first. The answer is hidden: the state of the Deco below tells.
      await read("/api/disconnect", { method: "POST", mode: "no-cors", body: "{}" }),
      await read("/api/snapshots", { mode: "no-cors" }),
    ]
  }, server.facts.url)
  expect(got.slice(0, 3)).toEqual(["blocked", "blocked", "blocked"])
  await expect(status(page)).toContainText("Connected")
  expect(await server.counts()).toMatchObject({ attempts: before.attempts, sessions: 1 })
  await elsewhere.close()
})
