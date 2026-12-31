import { expect, it } from "vitest"
import { connectionView } from "./connection"
import { emptySnapshot } from "./empty-snapshot"

const READ = 1797705000

function view(
  status: string,
  { age = 5, refreshing = false, autoRefresh = true, shownFor = 1000, read = READ as number | null } = {},
) {
  const now = READ + age
  return connectionView(
    { ...emptySnapshot(), status, pulled_at_unix: read },
    { refreshing, autoRefresh, shownAtUnix: now - shownFor },
    now,
  )
}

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
