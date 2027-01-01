import { expect, it } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { emptySnapshot } from "./empty-snapshot"
import { unitKey, unitRates } from "./units"

const unit = (changes: Partial<UiUnit>) =>
  ({ mac: "", nickname: "", ip: "", main: false, online: true, parent_mac: "", need_upgrade: false, new_version: "", ...changes }) as UiUnit
const snap = (changes: Partial<UiSnapshot>): UiSnapshot => ({ ...emptySnapshot(), units_reported: true, ...changes })

it("tells units without a MAC address apart", () => {
  expect(unitKey(unit({ mac: "A", nickname: "x" }))).toBe("A")
  expect(unitKey(unit({ nickname: "Hall", ip: "10.0.0.2" }))).not.toBe(unitKey(unit({ nickname: "Hall", ip: "10.0.0.3" })))
})

it("adds up the clients of a satellite that reports no speed", () => {
  const client = (down_kbps: number, up_kbps: number, changes: Partial<UiClient> = {}) =>
    ({ online: true, unit_mac: "b", down_kbps, up_kbps, ...changes }) as UiClient
  const clients = [client(5, 1), client(7, -1), client(99, 99, { online: false }), client(99, 99, { unit_mac: "C" })]
  const all = snap({ clients_reported: true, clients })
  const silent = unit({ mac: "B", down_kbps: 0, up_kbps: 0 })
  expect(unitRates(all, silent)).toEqual({ down: 12, up: 1, summed: true })
  // Its own speed counts when there is one, and the main Deco always speaks for itself.
  expect(unitRates(all, { ...silent, up_kbps: 3 })).toEqual({ down: 0, up: 3, summed: false })
  expect(unitRates(all, { ...silent, main: true })).toEqual({ down: 0, up: 0, summed: false })
  // Nothing to add up: what the Deco said stays, also when it said nothing.
  expect(unitRates(snap({}), silent)).toEqual({ down: 0, up: 0, summed: false })
  expect(unitRates({ ...all, clients: [] }, { ...silent, down_kbps: null, up_kbps: null })).toEqual({ down: null, up: null, summed: false })
})
