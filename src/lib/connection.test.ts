import { expect, it } from "vitest"
import type { UiConnectionState } from "~/bindings/UiConnectionState"
import { ago, connectionView, countdown, isSavedLogin } from "./connection"
import { emptySnapshot } from "./empty-snapshot"

const READ = 1797705000

function view(
  status: string,
  {
    age = 5,
    refreshing = false,
    returning = false,
    serverGone = false,
    autoRefresh = true,
    shownFor = 1000,
    read = READ as number | null,
    away = "" as UiConnectionState,
  } = {},
) {
  const now = READ + age
  return connectionView(
    { ...emptySnapshot(), status, pulled_at_unix: read, connection: { ...emptySnapshot().connection, state: away } },
    { refreshing, returning, serverGone, autoRefresh, shownAtUnix: now - shownFor },
    now,
  )
}

it("says first that the server of the page is gone, and keeps the data", () => {
  for (const away of ["", "locked", "paused"] as const) {
    const shown = view("connected", { serverGone: true, refreshing: true, away })
    expect(shown).toMatchObject({ state: "server_gone", word: "Server not reachable", hasData: true, outdated: true })
    expect(shown.attention).toBe("warn")
  }
})

it("follows the status of the snapshot", () => {
  expect(view("disconnected", { read: null })).toMatchObject({ state: "signed-out", word: "Signed out", time: "" })
  expect(view("connecting", { read: null })).toMatchObject({ state: "connecting", hasData: false })
  expect(view("connected")).toMatchObject({ state: "connected", tone: "ok", outdated: false, attention: null })
  expect(view("failed")).toMatchObject({ state: "failed", hasData: true, outdated: true, attention: "destructive" })
})

it("treats an unknown status as signed out", () => {
  expect(view("something else").state).toBe("signed-out")
})

it("shows a refresh only while connected", () => {
  expect(view("connected", { refreshing: true, age: 500 }).state).toBe("refreshing")
  expect(view("failed", { refreshing: true }).state).toBe("failed")
})

it("calls data old after 60 seconds, or 300 without automatic refresh", () => {
  expect(view("connected", { age: 60 }).state).toBe("connected")
  expect(view("connected", { age: 61 })).toMatchObject({ state: "stale", word: "Out of date", attention: "warn" })
  expect(view("connected", { age: 300, autoRefresh: false }).state).toBe("connected")
  expect(view("connected", { age: 301, autoRefresh: false }).state).toBe("stale")
})

it("gives a refresh 5 seconds after the window is shown again", () => {
  expect(view("connected", { age: 4000, shownFor: 4 }).state).toBe("connected")
  expect(view("connected", { age: 4000, shownFor: 5 }).state).toBe("stale")
})

it.each([
  ["locked", "Sign-in stopped", "destructive"],
  ["paused", "Paused", "warn"],
  ["waiting", "Waiting", "warn"],
  ["unreachable", "Not reachable", "warn"],
  ["host_key_changed", "Not trusted", "destructive"],
] as const)("shows %s before anything else, with the last data", (away, word, tone) => {
  for (const status of ["connected", "failed", "connecting", "disconnected"]) {
    const shown = view(status, { away, refreshing: true, returning: true })
    expect(shown).toMatchObject({ state: away, word, tone, attention: tone, outdated: true, hasData: true })
    expect(shown.time).not.toBe("")
  }
})

it("never has data of a Deco it cannot use", () => {
  expect(view("failed", { away: "unsupported" })).toMatchObject({ word: "Not supported", hasData: false, time: "" })
})

it("connects again with the last data on screen", () => {
  const back = view("disconnected", { returning: true, age: 600 })
  expect(back).toMatchObject({ state: "connecting", hasData: true, outdated: true, attention: null })
  expect(back.time).not.toBe("")
  expect(view("connecting", { age: 20 }).outdated).toBe(false)
})

it("counts down in minutes and seconds", () => {
  expect(countdown(142, 100)).toBe("0:42")
  expect(countdown(700, 99.5)).toBe("10:01")
  expect(countdown(90, 100)).toBe("0:00")
  expect(countdown(null, 100)).toBe("")
})

it("accepts a blank password only for the saved address and account", () => {
  const saved = { host: "192.168.68.1", email: "home@example.com" }
  expect(isSavedLogin(saved, " 192.168.68.1 ", "home@example.com")).toBe(true)
  expect(isSavedLogin(saved, "192.168.68.2", "home@example.com")).toBe(false)
  expect(isSavedLogin(saved, "192.168.68.1", "other@example.com")).toBe(false)
  expect(isSavedLogin(null, "", "")).toBe(false)
})

it("says how long ago the data was read", () => {
  expect(ago(1000, 1061)).toBe("1 minute ago")
  expect(ago(1000, 1000 + 12 * 60 + 59)).toBe("12 minutes ago")
  expect(ago(1000, 1000 + 3600)).toBe("1 hour ago")
  expect(ago(1000, 1000 + 5 * 3600)).toBe("5 hours ago")
  expect(ago(1000, 1000 + 50 * 3600)).toBe("2 days ago")
  expect(ago(null, 1000)).toBe("")
})
