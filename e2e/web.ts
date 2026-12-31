import type { Page } from "@playwright/test"
import type { SavedLoginView } from "../src/bindings/SavedLoginView.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { emptySnapshot } from "../src/lib/empty-snapshot.ts"
import { PULLED_AT } from "./fixtures.ts"

type Refusal = [status: number, text: string]
type Start = {
  snapshot: UiSnapshot
  login?: SavedLoginView | null
  appearance?: string
  signedIn?: boolean
  gone?: boolean
  /** Commands that are refused. */
  refuse?: Record<string, Refusal>
}

declare global {
  interface Window {
    __SERVER__: {
      calls: { cmd: string; args: unknown }[]
      signedIn: boolean
      gone: boolean
      refuse: Record<string, Refusal>
      streams: number
      emit: (snap: UiSnapshot) => void
      /** Ends every open stream. */
      cut: () => void
    }
  }
}

/** Opens the page as a browser gets it, with a stand-in for the server. */
export async function openWeb(page: Page, start: Start): Promise<void> {
  await page.clock.install({ time: (PULLED_AT + 5) * 1000 })
  await page.addInitScript(
    ({ snapshot, login, appearance, signedIn = true, gone = false, refuse = {}, empty }: Start & { empty: UiSnapshot }) => {
      if (appearance) localStorage.setItem("deco-appearance", appearance)
      let current = snapshot
      const open = new Set<Stream>()
      class Stream {
        onmessage?: (event: { data: string }) => void
        onerror?: () => void
        constructor() {
          setTimeout(() => {
            if (server.gone || !server.signedIn) return this.onerror?.()
            open.add(this)
            server.streams = open.size
            this.onmessage?.({ data: JSON.stringify(current) })
          })
        }
        close() {
          open.delete(this)
          server.streams = open.size
        }
      }
      const server: Window["__SERVER__"] = {
        calls: [],
        signedIn,
        gone,
        refuse,
        streams: 0,
        emit(snap) {
          current = snap
          for (const stream of open) stream.onmessage?.({ data: JSON.stringify(snap) })
        },
        cut() {
          for (const stream of [...open]) stream.onerror?.()
        },
      }
      window.__SERVER__ = server
      const run = (cmd: string): [number, unknown] => {
        const refusal = server.refuse[cmd]
        if (refusal) return refusal
        if (cmd === "sign_in") server.signedIn = true
        else if (!server.signedIn) return [401, "Sign in to this server first."]
        else if (cmd === "sign_out") server.signedIn = false
        else if (cmd === "current_snapshot") return [200, current]
        else if (cmd === "saved_login") return [200, login ?? null]
        else if (cmd === "forget_login") login = null
        else if (cmd === "disconnect") server.emit(empty)
        else if (cmd === "connect") server.emit({ ...current, status: "connecting", error: "", connection: empty.connection })
        return [200, null]
      }
      Object.assign(window, {
        EventSource: Stream,
        fetch: async (url: string, init: { body: string }) => {
          const cmd = url.replace("/api/", "")
          server.calls.push({ cmd, args: JSON.parse(init.body) })
          if (server.gone) throw new TypeError("no answer")
          const [status, body] = run(cmd)
          return Response.json(body, { status })
        },
      })
    },
    { ...start, empty: emptySnapshot() },
  )
  await page.goto("/")
}

export const commands = (page: Page, cmd: string) =>
  page.evaluate((name) => window.__SERVER__.calls.filter((call) => call.cmd === name).map((call) => call.args), cmd)

/** The server stops, or answers again. */
export const setGone = (page: Page, gone: boolean) =>
  page.evaluate((it) => {
    window.__SERVER__.gone = it
    if (it) window.__SERVER__.cut()
  }, gone)

export const emitWeb = (page: Page, snap: UiSnapshot) => page.evaluate((it) => window.__SERVER__.emit(it), snap)
