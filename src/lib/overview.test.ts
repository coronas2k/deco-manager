import { expect, it } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { connectionView } from "./connection"
import { emptySnapshot } from "./empty-snapshot"
import { busiestFirst, mainRates, summary, verdict } from "./overview"

const READ = 1797705000
const unit = (changes: Partial<UiUnit>) => ({ online: true, main: false, ...changes }) as UiUnit
const client = (mac: string, down: number, up = 0, online = true) =>
  ({ mac, name: mac, ip: "", down_kbps: down, up_kbps: up, online }) as UiClient

function answer(changes: Partial<UiSnapshot>, age = 5) {
  const snap = { ...emptySnapshot(), status: "connected", pulled_at_unix: READ, ...changes }
  return verdict(snap, connectionView(snap, { refreshing: false, returning: false, serverGone: false, autoRefresh: true, shownAtUnix: 0 }, READ + age))
}

it("answers whether the internet works", () => {
  const units = [unit({ main: true }), unit({ online: false })]
  expect(answer({ internet: "online" })).toEqual({ tone: "ok", text: "Internet is online" })
  expect(answer({ internet: "offline", units })).toEqual({ tone: "destructive", text: "Internet is offline" })
  expect(answer({ internet: "unreported", units })).toEqual({ tone: "idle", text: "Internet status not reported" })
  expect(answer({ internet: "online", units })).toEqual({ tone: "warn", text: "Internet is online, 1 Deco is offline" })
  expect(answer({ internet: "online", units: [...units, unit({ online: false })] }).text).toBe(
    "Internet is online, 2 Decos are offline",
  )
})

it("speaks of the past when the data is old", () => {
  const old = answer({ internet: "online", units: [unit({ online: false })] }, 100)
  expect(old).toEqual({ tone: "idle", text: expect.stringMatching(/^Internet was online at \d\d:\d\d:00$/) })
  expect(answer({ internet: "offline", status: "failed" }).text).toMatch(/^Internet was offline at/)
  expect(answer({ status: "failed" }).text).toBe("Internet status not reported")
})

it("counts what is online", () => {
  const snap = {
    ...emptySnapshot(),
    units_reported: true,
    units: [unit({ need_upgrade: true }), unit({ online: false })],
    clients_reported: true,
    clients: [client("a", 0), client("b", 0, 0, false)],
  }
  expect(summary(snap)).toEqual(["Decos 1/2 online", "Clients 1/2 online", "1 update available"])
  expect(summary(emptySnapshot())).toEqual(["Decos not reported", "Clients not reported"])
})

it("takes the rates of the main Deco only", () => {
  const rates = (units: UiUnit[]) => mainRates({ ...emptySnapshot(), units })
  expect(rates([unit({ down_kbps: 1, up_kbps: 1 }), unit({ main: true, down_kbps: 28, up_kbps: 4 })])).toEqual({
    down: 28,
    up: 4,
  })
  expect(rates([unit({ down_kbps: 1, up_kbps: 1 })])).toEqual({ down: -1, up: -1 })
})

it("sorts online clients by traffic", () => {
  expect(busiestFirst([client("idle", 0), client("off", 99, 0, false), client("busy", 5, 5), client("none", -1, -1)])).toEqual(
    ["busy", "idle", "none"],
  )
})

it("keeps the order while the same clients are online", () => {
  const before = busiestFirst([client("a", 9), client("b", 1)])
  expect(busiestFirst([client("a", 1), client("b", 9)], before)).toBe(before)
  expect(busiestFirst([client("a", 1), client("b", 9), client("c", 5)], before)).toEqual(["b", "c", "a"])
})
