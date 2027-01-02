import AxeBuilder from "@axe-core/playwright"
import { expect, type Page, test as base } from "@playwright/test"
import { readFileSync } from "node:fs"
import type { SavedLoginView } from "../src/bindings/SavedLoginView.ts"
import type { Setting } from "../src/bindings/Setting.ts"
import type { SettingChange } from "../src/bindings/SettingChange.ts"
import type { SettingState } from "../src/bindings/SettingState.ts"
import type { SettingsState } from "../src/bindings/SettingsState.ts"
import type { UiClient } from "../src/bindings/UiClient.ts"
import type { UiConnection } from "../src/bindings/UiConnection.ts"
import type { UiFoundDeco } from "../src/bindings/UiFoundDeco.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import type { UiUnit } from "../src/bindings/UiUnit.ts"
import { emptySnapshot } from "../src/lib/empty-snapshot.ts"

export const PULLED_AT = 1797705000

/**
 * What the Rust core makes of the recorded replies. A Rust test keeps this file right.
 * It is older than the monthly report and ECO mode, which stay "not reported" here.
 */
const recorded: UiSnapshot = {
  ...emptySnapshot(),
  ...JSON.parse(readFileSync(new URL("../fixtures/snapshot.json", import.meta.url), "utf8")),
}

/**
 * As a router. The recorded Deco says "AP", but its other replies are those of a router:
 * with addresses, rules and profiles that an access point does not have.
 */
export function recordedSnapshot(changes: Partial<UiSnapshot> = {}): UiSnapshot {
  const { connection } = emptySnapshot()
  return { ...structuredClone(recorded), mode: "Router", connection, pulled_at_unix: PULLED_AT, ...changes }
}

export function signedOut(): UiSnapshot {
  return emptySnapshot()
}

/** The recorded data, and a reason to stay away from the router. */
export function away(connection: Partial<UiConnection>, changes: Partial<UiSnapshot> = {}): UiSnapshot {
  const error = connection.state === "locked" ? "The Deco refused the email or password." : ""
  return recordedSnapshot({ status: "disconnected", error, ...changes, connection: { ...emptySnapshot().connection, ...connection } })
}

export function unit(changes: Partial<UiUnit>): UiUnit {
  return { ...structuredClone(recorded.units[1]), main: false, online: true, ...changes }
}

export function client(changes: Partial<UiClient>): UiClient {
  return { ...structuredClone(recorded.clients[0]), online: true, ...changes }
}

type Call = { cmd: string; args?: unknown }
type Start = {
  snapshot: UiSnapshot
  login?: SavedLoginView | null | "locked"
  nextPull?: UiSnapshot | null
  appearance?: string
  /** What a search finds, or the sentence it fails with. Without it, a search does not end. */
  found?: UiFoundDeco[] | string
  /** Commands that are refused, with the sentence they answer. */
  refuse?: Record<string, string>
  /** What other commands answer. */
  answers?: Record<string, unknown>
}

declare global {
  interface Window {
    __CALLS__: Call[]
    /** What the other commands answer. A test may change it. */
    __ANSWERS__: Record<string, unknown>
    __EMIT__: (snap: UiSnapshot) => void
    /** Android's Back. False when the app does not listen, and Android would close it. */
    __BACK__: () => boolean
  }
}

/** Opens the app with a stand-in for the Rust side. The clock stands 5 seconds after the last read. */
export async function open(page: Page, start: Start): Promise<void> {
  await page.clock.install({ time: (PULLED_AT + 5) * 1000 })
  await page.addInitScript(
    ({ snapshot, login, nextPull, appearance, found, refuse, answers, settings, empty }: Start & { settings: SettingsState; empty: UiSnapshot }) => {
      if (appearance) localStorage.setItem("deco-appearance", appearance)
      const callbacks = new Map<number, (payload: unknown) => void>()
      const listeners = new Map<number, number>()
      let nextId = 1
      let current = snapshot
      let onBack: { id: number; index: number } | undefined
      window.__CALLS__ = []
      window.__EMIT__ = (snap) => {
        current = snap
        for (const [id, handler] of listeners) callbacks.get(handler)?.({ event: "snapshot", id, payload: snap })
      }
      window.__BACK__ = () => {
        if (onBack) callbacks.get(onBack.id)?.({ index: onBack.index++, message: { canGoBack: false } })
        return onBack !== undefined
      }
      const invoke = async (cmd: string, args: Record<string, unknown> = {}) => {
        window.__CALLS__.push({ cmd, args })
        const refusal = refuse?.[cmd]
        if (refusal) throw refusal
        switch (cmd) {
          case "plugin:event|listen": {
            const id = nextId++
            listeners.set(id, args.handler as number)
            return id
          }
          case "plugin:app|register_listener":
            onBack = { id: (args.handler as { id: number }).id, index: 0 }
            return null
          case "plugin:app|remove_listener":
            if (onBack?.id === args.channelId) onBack = undefined
            return null
          case "current_snapshot":
            return current
          case "saved_login":
            // A locked login store answers only after the user has unlocked it.
            return login === "locked" ? new Promise(() => {}) : (login ?? null)
          case "pull":
            if (nextPull) setTimeout(() => window.__EMIT__(nextPull), 10)
            return null
          case "discover":
            if (found === undefined) return new Promise(() => {})
            if (typeof found === "string") throw found
            return found
          case "connect":
            window.__EMIT__({ ...current, status: "connecting", error: "", connection: empty.connection })
            return null
          case "disconnect":
            window.__EMIT__(empty)
            return null
          case "forget_login":
            login = null
            return null
          default:
            return window.__ANSWERS__[cmd] ?? null
        }
      }
      window.__ANSWERS__ = { setting_state: settings, ...answers }
      Object.assign(window, {
        __TAURI_INTERNALS__: {
          invoke,
          transformCallback(callback: (payload: unknown) => void) {
            const id = nextId++
            callbacks.set(id, callback)
            return id
          },
          unregisterCallback: (id: number) => callbacks.delete(id),
        },
        __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: (_: string, id: number) => listeners.delete(id) },
      })
    },
    { ...start, settings: settings(), empty: emptySnapshot() },
  )
  await page.goto("/")
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible()
}

const simple = (on: boolean) => ({ reply: `{\n  "enable": ${on}\n}`, on, refusal: null })

/** A change of a switch has its name. */
const whole = (change: Partial<SettingChange>): SettingChange => ({
  kind: change.setting ?? "",
  target: "",
  setting: null,
  on: false,
  since_ms: 5,
  stage: "done",
  text: "Done. The Deco shows the new setting.",
  before: "",
  wanted: "",
  ...change,
})

/** What the Rust side says about the settings of the recorded Deco. */
export function settings(
  changes: Partial<Record<Setting, Partial<SettingState>>> = {},
  change: Partial<SettingChange> | null = null,
  more: Partial<SettingsState> = {},
): SettingsState {
  const recorded: Record<Setting, Omit<SettingState, "setting">> = {
    night_mode: {
      reply: '{\n  "enable": true,\n  "enable_night_mode": true,\n  "time_begin": 1320,\n  "time_end": 420\n}',
      on: true,
      refusal: null,
    },
    fast_roaming: simple(true),
    beamforming: simple(true),
    client_isolation: simple(false),
    upnp: simple(true),
    sip_alg: simple(true),
    led_power: {
      reply: '{\n  "enable": true,\n  "enable_night_mode": true,\n  "time_begin": 1320,\n  "time_end": 420\n}',
      on: true,
      refusal: null,
    },
    // Not every Deco has it.
    monthly_report: { reply: null, on: null, refusal: null },
  }
  const all = Object.entries(recorded) as [Setting, Omit<SettingState, "setting">][]
  return {
    settings: all.map(([setting, it]) => ({ setting, ...it, ...changes[setting] })),
    change: change && whole(change),
    clients: [],
    units: [],
    blocked: null,
    reservations: null,
    routes: null,
    app_qos: null,
    qos: null,
    guest: null,
    mlo: null,
    eco: null,
    ...more,
  }
}

export const LOGIN: SavedLoginView = { host: "192.168.68.1", email: "home@example.com" }

export const connected = (page: Page, changes: Partial<UiSnapshot> = {}, start: Partial<Start> = {}) =>
  open(page, { snapshot: recordedSnapshot(changes), login: LOGIN, ...start })

export async function calls(page: Page, cmd: string): Promise<number> {
  return page.evaluate((name) => window.__CALLS__.filter((call) => call.cmd === name).length, cmd)
}

/** What the app sent with each call of a command. */
export async function sent(page: Page, cmd: string): Promise<unknown[]> {
  return page.evaluate((name) => window.__CALLS__.filter((call) => call.cmd === name).map((call) => call.args), cmd)
}

export const emit = (page: Page, snap: UiSnapshot) => page.evaluate((it) => window.__EMIT__(it), snap)

export const pressBack = (page: Page) => page.evaluate(() => window.__BACK__())

/**
 * Menus and dialogs fade and grow into place. Halfway there, colours and sizes are not what the user gets.
 * What turns for ever does not count, nor does a sheet, whose animation follows the finger and not the clock.
 */
export const settled = (page: Page) =>
  expect
    .poll(() =>
      page.evaluate(() => {
        const ends = (it: Animation) => it.timeline === document.timeline && it.effect?.getComputedTiming().endTime !== Infinity
        return document.getAnimations().filter((it) => it.playState === "running" && ends(it)).length
      }),
    )
    .toBe(0)

/** Checks what is on screen against WCAG 2.2 AA. */
export async function expectAccessible(page: Page): Promise<void> {
  await settled(page)
  const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"]).analyze()
  expect(violations.map((it) => `${it.id}: ${it.nodes.map((node) => node.target).join(", ")}`)).toEqual([])
}

/** Fails a test on any error, blocked style or blocked request, whatever else it checks. */
export const test = base.extend<{ quiet: void }>({
  quiet: [
    async ({ page }, use) => {
      const problems: string[] = []
      page.on("pageerror", (error) => problems.push(String(error)))
      page.on("console", (message) => {
        if (message.type() === "error" || message.type() === "warning") problems.push(message.text())
      })
      await use()
      expect(problems).toEqual([])
    },
    { auto: true },
  ],
})

export { expect }
