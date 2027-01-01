import { expect, it } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { emptySnapshot } from "./empty-snapshot"
import { clientCount, connectedThrough, firmwareLabel, firmwareName, unitKey, unitRates, unitsSummary, updateLabel } from "./units"

const unit = (changes: Partial<UiUnit>) =>
  ({ mac: "", nickname: "", ip: "", main: false, online: true, parent_mac: "", need_upgrade: false, new_version: "", ...changes }) as UiUnit
const snap = (changes: Partial<UiSnapshot>): UiSnapshot => ({ ...emptySnapshot(), units_reported: true, ...changes })

it("tells units without a MAC address apart", () => {
  expect(unitKey(unit({ mac: "A", nickname: "x" }))).toBe("A")
  expect(unitKey(unit({ nickname: "Hall", ip: "10.0.0.2" }))).not.toBe(unitKey(unit({ nickname: "Hall", ip: "10.0.0.3" })))
})

it("counts units and updates", () => {
  expect(unitsSummary(emptySnapshot())).toBe("Not reported")
  expect(unitsSummary(snap({}))).toBe("0 units")
  expect(unitsSummary(snap({ units: [unit({})] }))).toBe("1 unit")
  const old = unit({ need_upgrade: true })
  expect(unitsSummary(snap({ units: [unit({}), old] }))).toBe("2 units, 1 update")
  expect(unitsSummary(snap({ units: [old, old] }))).toBe("2 units, 2 updates")
})

it("names the Deco that another one is connected through", () => {
  const main = unit({ mac: "A", nickname: "Hall", main: true })
  const nameless = unit({ mac: "B", parent_mac: "A" })
  const units = [main, nameless]
  expect(connectedThrough(main, units)).toBe("Internet")
  expect(connectedThrough(nameless, units)).toBe("Hall")
  expect(connectedThrough(unit({ mac: "C", parent_mac: "B" }), units)).toBe("Deco satellite")
  expect(connectedThrough(unit({ mac: "C", parent_mac: "Z" }), units)).toBe("")
  expect(connectedThrough(unit({ mac: "C" }), [...units, unit({})])).toBe("")
  const own = unit({ mac: "D", parent_mac: "D" })
  expect(connectedThrough(own, [main, own])).toBe("")
})

it("describes firmware", () => {
  const it = { model: "BE63", hardware: "1.0", current_version: "1.3.4", new_version: "1.3.6", need_upgrade: true }
  expect(firmwareName(it)).toBe("BE63 · 1.0")
  expect(firmwareName({ ...it, model: "", hardware: "" })).toBe("Deco")
  expect(firmwareLabel(it)).toBe("1.3.4 · Update 1.3.6")
  expect(firmwareLabel({ ...it, current_version: "", need_upgrade: false })).toBe("— · Up to date")
  expect(updateLabel({ need_upgrade: true, new_version: "" })).toBe("Update available")
})

it("counts the online clients of a Deco, or says nothing", () => {
  const clients = [
    { unit_mac: "A", online: true },
    { unit_mac: "A", online: false },
    { unit_mac: "B", online: true },
  ] as UiClient[]
  expect(clientCount(snap({ clients }), unit({ mac: "A" }))).toBe("")
  expect(clientCount(snap({ clients, clients_reported: true }), unit({ mac: "A" }))).toBe("1")
  expect(clientCount(snap({ clients, clients_reported: true }), unit({ mac: "C" }))).toBe("0")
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
