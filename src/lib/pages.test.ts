import { describe, expect, it } from "vitest"
import type { ConnectionState } from "./connection"
import { backStep, backSteps, type Open, type Stage, stageFor } from "./pages"

const stage = (state: ConnectionState, changes: Partial<Parameters<typeof stageFor>[0]> = {}) =>
  stageFor({ state, hasData: true, started: true, reading: false, signingIn: false, ...changes })

describe("which page a state shows", () => {
  const table: [ConnectionState, withData: Stage, without: Stage][] = [
    ["connected", "pages", "placeholders"],
    ["refreshing", "pages", "placeholders"],
    ["connecting", "pages", "placeholders"],
    ["stale", "pages", "gate"],
    ["paused", "pages", "gate"],
    ["waiting", "pages", "gate"],
    ["unreachable", "pages", "gate"],
    ["failed", "pages", "gate"],
    ["server_gone", "pages", "gate"],
    ["locked", "gate", "gate"],
    ["host_key_changed", "gate", "gate"],
    ["signed-out", "gate", "gate"],
    ["unsupported", "gate", "gate"],
  ]
  it.each(table)("%s", (state, withData, without) => {
    expect(stage(state)).toBe(withData)
    expect(stage(state, { hasData: false })).toBe(without)
  })
  it("shows the last reading only when there is one", () => {
    for (const state of ["locked", "host_key_changed"] as const) {
      expect(stage(state, { reading: true })).toBe("pages")
      expect(stage(state, { reading: true, hasData: false })).toBe("gate")
    }
    expect(stage("signed-out", { reading: true })).toBe("gate")
  })
  it("stays on the sign-in page while it connects, also over old data", () => {
    expect(stage("connecting", { signingIn: true })).toBe("gate")
    expect(stage("connecting", { signingIn: true, hasData: false })).toBe("gate")
  })
  it("does not show the form before the login store has answered", () => {
    expect(stage("signed-out", { started: false, hasData: false })).toBe("placeholders")
  })
})

describe("Back", () => {
  const closed: Open = { menu: false, find: false, question: false, panel: false, sub: false, page: false }
  it("closes one thing after the other and then leaves", () => {
    const open: Open = { menu: true, find: true, question: true, panel: true, sub: true, page: true }
    const steps: string[] = []
    for (let next = backStep(open); next; next = backStep(open)) {
      expect(backSteps(open)).toBe(6 - steps.length)
      steps.push(next)
      open[next] = false
    }
    expect(steps).toEqual(["menu", "find", "question", "panel", "sub", "page"])
  })
  it("leaves the app from Network", () => {
    expect(backStep(closed)).toBeNull()
    expect(backSteps(closed)).toBe(0)
  })
})
