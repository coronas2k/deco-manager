import { expect, it } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { clientGroups, type Filter, firstSort, NO_FILTER, type SortKey } from "./clients"
import { emptySnapshot } from "./empty-snapshot"
import { isPrivateMac, kindLabel } from "./format"

const client = (name: string, changes: Partial<UiClient> = {}): UiClient => ({
  name,
  kind: "phone",
  mac: `mac-${name}`,
  ip: "",
  down_kbps: 0,
  up_kbps: 0,
  interface: "band5",
  online: true,
  internet_paused: false,
  enable_priority: false,
  unit_mac: "",
  ...changes,
})

const CLIENTS = [
  client("Workstation", { kind: "pc", ip: "192.168.68.100", interface: "wired", unit_mac: "AA:01", down_kbps: 6400 }),
  client("iPhone", { ip: "192.168.68.21", mac: "A6:11:22:33:44:55", unit_mac: "aa:02 ", down_kbps: 19000, up_kbps: 1 }),
  client("Smart Plug", { kind: "iot_device", ip: "192.168.68.3", online: false, unit_mac: "AA:02", down_kbps: 99999 }),
  client("", { kind: "", mac: "", ip: "10.0.0.1", up_kbps: -1, down_kbps: -1 }),
]
const SNAP: UiSnapshot = {
  ...emptySnapshot(),
  units: [{ mac: "AA:01" }, { mac: "AA:02" }] as UiUnit[],
  clients: CLIENTS,
  blocked_clients: [{ name: "Old Phone", mac: "B0:0B", kind: "phone" }],
}

const groups = (filter: Partial<Filter> = {}, snap = SNAP) => clientGroups(snap, { ...NO_FILTER, ...filter }, firstSort("name"))
const found = (text: string) => {
  const { online, offline } = groups({ text })
  return [...online, ...offline].map((it) => it.name)
}

it("searches name, IP, MAC, type and link, ignoring case", () => {
  expect(found("WORK")).toEqual(["Workstation"])
  expect(found("68.21")).toEqual(["iPhone"])
  expect(found("a6:11")).toEqual(["iPhone"])
  expect(found("iot")).toEqual(["Smart Plug"])
  expect(found("wired")).toEqual(["Workstation"])
  expect(found(" unknown device ")).toEqual([""])
  expect(found("nothing")).toEqual([])
})

it("combines search with the filters and counts what is left", () => {
  expect(groups()).toMatchObject({ shown: 4, total: 4 })
  const unit = groups({ unit: "aa:02" })
  expect(unit).toMatchObject({ shown: 2, total: 4, blocked: [] })
  expect(groups({ unit: "aa:02", status: "offline" })).toMatchObject({ shown: 1, online: [] })
  expect(groups({ unit: "aa:02", status: "offline", text: "iphone" }).shown).toBe(0)
})

it("ignores the Deco filter while there is nothing to choose from", () => {
  expect(groups({ unit: "aa:02" }, { ...SNAP, units: SNAP.units.slice(1) }).shown).toBe(4)
})

it("searches blocked devices, and hides them behind the other filters", () => {
  expect(groups({ text: "old" })).toMatchObject({ shown: 0, blocked: [{ name: "Old Phone" }] })
  expect(groups({ text: "iphone" }).blocked).toEqual([])
  expect(groups({ status: "online" }).blocked).toEqual([])
})

it("sorts by each of the seven keys in both directions", () => {
  const all = CLIENTS.map((it) => ({ ...it, online: true }))
  const order = (key: SortKey, descending: boolean) =>
    clientGroups({ ...SNAP, clients: all }, NO_FILTER, { key, descending }).online.map((it) => (it.name || "?")[0])
  expect(order("name", false).join("")).toBe("iS?W")
  expect(order("name", true).join("")).toBe("W?Si")
  expect(order("ip", false).join("")).toBe("?SiW")
  expect(order("ip", true).join("")).toBe("WiS?")
  expect(order("mac", false).join("")).toBe("?iSW")
  expect(order("mac", true).join("")).toBe("WSi?")
  expect(order("down", true).join("")).toBe("SiW?")
  expect(order("down", false).join("")).toBe("?WiS")
  expect(order("up", true).join("")).toBe("iSW?")
  expect(order("up", false).join("")).toBe("?SWi")
  // Equal values follow the name, in both directions.
  expect(order("kind", false).join("")).toBe("?SWi")
  expect(order("kind", true).join("")).toBe("iWS?")
  expect(order("link", false).join("")).toBe("iS?W")
  expect(order("link", true).join("")).toBe("WiS?")
})

it("gives an offline client no rate", () => {
  const clients = [client("slow", { online: false, down_kbps: 5 }), client("a", { online: false, down_kbps: 99 })]
  const { offline } = clientGroups({ ...SNAP, clients }, NO_FILTER, firstSort("down"))
  expect(offline.map((it) => it.name)).toEqual(["a", "slow"])
})

it("shows a client that is listed twice once", () => {
  expect(groups({}, { ...SNAP, clients: [CLIENTS[0], CLIENTS[0]] })).toMatchObject({ shown: 1, total: 1 })
})

it("names client types", () => {
  expect(["phone", "SMART_TV", "game-console", "desktop", "", "door_bell"].map(kindLabel)).toEqual([
    "Phone",
    "TV",
    "Game console",
    "PC",
    "",
    "door bell",
  ])
})

it("knows a private address", () => {
  expect(isPrivateMac("A6:11:22:33:44:55")).toBe(true)
  expect(isPrivateMac("a4-11-22-33-44-55")).toBe(false)
  expect(isPrivateMac("03:11:22:33:44:55")).toBe(false)
  expect(isPrivateMac("A6:11")).toBe(false)
})
