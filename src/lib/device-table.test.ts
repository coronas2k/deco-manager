import { expect, test } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import {
  behindCount,
  descending,
  devicesOf,
  filterMenus,
  type Filters,
  nextOrder,
  NO_FILTERS,
  passes,
  sortDevices,
  type SortKey,
  toggled,
} from "~/lib/device-table"
import { emptySnapshot } from "~/lib/empty-snapshot"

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
  unit_mac: "A1",
  ...changes,
})
const unit = (mac: string, nickname: string, changes: Partial<UiUnit> = {}) =>
  ({ mac, nickname, ip: "", main: false, parent_mac: "", online: true, ...changes }) as UiUnit
const home = (clients: UiClient[], units = [unit("A1", "Hall", { main: true }), unit("A2", "Attic")]): UiSnapshot => ({
  ...emptySnapshot(),
  units,
  clients,
  clients_reported: true,
})
const choice = (value: string, label = value) => ({ value, label })

const names = (snap: UiSnapshot, key: SortKey, turned = false) =>
  sortDevices(devicesOf(snap), { key, turned }).map((it) => it.client.name || "?")

test("rates sort from the highest first, words from A", () => {
  expect(descending({ key: "down", turned: false })).toBe(true)
  expect(descending({ key: "up", turned: true })).toBe(false)
  expect(descending({ key: "name", turned: false })).toBe(false)
  expect(descending({ key: "ip", turned: true })).toBe(true)
})

test("names sort by their numbers, and a device without a name comes last both ways", () => {
  const snap = home([client("TV 10"), client(""), client("tv 9"), client("Lamp")])
  expect(names(snap, "name")).toEqual(["Lamp", "tv 9", "TV 10", "?"])
  expect(names(snap, "name", true)).toEqual(["TV 10", "tv 9", "Lamp", "?"])
})

test("Decos sort by name, and an unknown Deco comes last", () => {
  const snap = home([
    client("a", { unit_mac: "A1" }),
    client("b", { unit_mac: "gone" }),
    client("c", { unit_mac: "a2" }),
    client("d", { unit_mac: "" }),
  ])
  expect(names(snap, "unit")).toEqual(["c", "a", "b", "d"])
  expect(names(snap, "unit", true)).toEqual(["a", "c", "b", "d"])
})

test("links sort from the wire to 2.4 GHz, then those that the app does not know", () => {
  const links = ["", "band2_4", "zigbee", "band6", "wired", "band5_1", "mlo"]
  const snap = home(links.map((it) => client(it || "none", { interface: it })))
  const order = ["wired", "mlo", "band6", "band5_1", "band2_4", "zigbee"]
  expect(names(snap, "link")).toEqual([...order, "none"])
  expect(names(snap, "link", true)).toEqual([...order.reverse(), "none"])
})

test("IP addresses sort as numbers, and what is no address comes last", () => {
  const snap = home(["10.0.0.100", "", "10.0.0.9", "9.1.1.1", "10.0.0.999"].map((ip) => client(ip || "none", { ip })))
  expect(names(snap, "ip")).toEqual(["9.1.1.1", "10.0.0.9", "10.0.0.100", "10.0.0.999", "none"])
  expect(names(snap, "ip", true)).toEqual(["10.0.0.100", "10.0.0.9", "9.1.1.1", "10.0.0.999", "none"])
})

test("a device without a MAC address comes last by it", () => {
  const snap = home([client("x", { mac: "", ip: "1" }), client("b", { mac: "02" }), client("a", { mac: "01" })])
  expect(names(snap, "mac")).toEqual(["a", "b", "x"])
  expect(names(snap, "mac", true)).toEqual(["b", "a", "x"])
})

test("offline devices are last in every order, and those without a value last among them", () => {
  const snap = home([client("a", { online: false }), client("b"), client("", { online: false, mac: "1" }), client(""), client("c")])
  expect(names(snap, "name")).toEqual(["b", "c", "?", "a", "?"])
  expect(names(snap, "name", true)).toEqual(["c", "b", "?", "a", "?"])
})

test("a count stands for the offline devices, unless there are no others or the user asks for them", () => {
  const off = client("off", { online: false })
  const behind = (clients: UiClient[], filters = NO_FILTERS) => behindCount(devicesOf(home(clients)), filters)
  expect(behind([client("on"), off])).toBe(1)
  expect(behind([client("on")])).toBe(0)
  expect(behind([off])).toBe(0)
  expect(behind([])).toBe(0)
  expect(behind([client("on"), off], { ...NO_FILTERS, status: [choice("Idle"), choice("Offline")] })).toBe(0)
  expect(behind([client("on"), off], { ...NO_FILTERS, kind: [choice("Phone")] })).toBe(1)
})

test("by a rate, offline devices are last in both directions, after those without a rate", () => {
  const snap = home([
    client("off", { online: false, down_kbps: 9000 }),
    client("none", { down_kbps: -1 }),
    client("idle 2"),
    client("idle 1"),
    client("fast", { down_kbps: 500 }),
    client("slow", { down_kbps: 5 }),
  ])
  expect(names(snap, "down")).toEqual(["fast", "slow", "idle 1", "idle 2", "none", "off"])
  expect(names(snap, "down", true)).toEqual(["idle 1", "idle 2", "slow", "fast", "none", "off"])
})

test("says a rate, or why there is none", () => {
  const shown = (changes: Partial<UiClient>) => {
    const { down, up, traits, quiet } = devicesOf(home([client("x", changes)]))[0]
    return [down, up, traits.status, quiet]
  }
  expect(shown({ down_kbps: 2500, up_kbps: 30 })).toEqual(["2.5 Mbps", "30 kbps", "Active", false])
  expect(shown({ up_kbps: 30 })).toEqual(["0 kbps", "30 kbps", "Active", false])
  expect(shown({})).toEqual(["Idle", "—", "Idle", true])
  expect(shown({ internet_paused: true })).toEqual(["Paused", "—", "Idle", true])
  expect(shown({ down_kbps: -1, up_kbps: -1 })).toEqual(["- -", "- -", "Idle", true])
  expect(shown({ online: false, internet_paused: true, down_kbps: 5 })).toEqual(["Offline", "—", "Offline", true])
})

test("lists a device once that the router reports twice", () => {
  expect(devicesOf(home([client("old", { mac: "1" }), client("new", { mac: "1" })])).map((it) => it.client.name)).toEqual(["new"])
})

test("rows keep their places until there is a reason", () => {
  const first = { sort: { key: "down", turned: false } } as const
  const at = (a: number, b: number, more: UiClient[] = []) =>
    devicesOf(home([client("a", { down_kbps: a }), client("b", { down_kbps: b }), ...more]))
  const order = nextOrder(undefined, at(1, 2), first)
  expect(order.keys).toEqual(["mac-b", "mac-a"])
  // Other rates alone change nothing. An offline device that is new goes to the end.
  const later = nextOrder(order, at(5, 2), first)
  expect(later.keys).toEqual(["mac-b", "mac-a"])
  const off = client("0", { online: false })
  expect(nextOrder(later, at(5, 2, [off]), first).keys).toEqual(["mac-b", "mac-a", "mac-0"])
  // A press on a header, a filter or Refresh, or another device online.
  expect(nextOrder(later, at(5, 2), { ...first }).keys).toEqual(["mac-a", "mac-b"])
  expect(nextOrder(later, at(5, 2, [client("c", { down_kbps: 9 })]), first).keys).toEqual(["mac-c", "mac-a", "mac-b"])
  expect(nextOrder(later, devicesOf(home([client("a", { down_kbps: 5 }), client("c")])), first).keys).toEqual(["mac-a", "mac-c"])
})

const mixed = home([
  client("1", { unit_mac: "A1", kind: "phone", interface: "wired", down_kbps: 5 }),
  client("2", { unit_mac: "A2", kind: "phone", interface: "band5" }),
  client("3", { unit_mac: "A2", kind: "tv", interface: "band5", online: false }),
  client("4", { unit_mac: "", kind: "", interface: "" }),
])
const left = (filters: Filters) => devicesOf(mixed).filter((it) => passes(it, filters)).map((it) => it.client.name)

test("choices in one filter add up, and the filters narrow down together", () => {
  expect(left(NO_FILTERS)).toEqual(["1", "2", "3", "4"])
  const both = toggled(toggled(NO_FILTERS, "unit", choice("A1")), "unit", choice("A2"))
  expect(left(both)).toEqual(["1", "2", "3"])
  const phones = toggled(both, "kind", choice("Phone"))
  expect(left(phones)).toEqual(["1", "2"])
  expect(left(toggled(phones, "status", choice("Offline")))).toEqual([])
  expect(left(toggled(phones, "unit", choice("A1")))).toEqual(["2"])
  expect(left(toggled(NO_FILTERS, "link", choice("Not reported")))).toEqual(["4"])
})

test("offers what occurs, with the devices that each choice gives beside the other filters", () => {
  const menus = (filters: Filters) =>
    Object.fromEntries(
      filterMenus(mixed, devicesOf(mixed), filters).map((it) => [it.key, it.options.map((o) => `${o.label} ${o.count}`)]),
    )
  expect(menus(NO_FILTERS)).toEqual({
    unit: ["Hall 1", "Attic 2", "Not reported 1"],
    kind: ["Phone 2", "TV 1", "Not reported 1"],
    link: ["Wired 1", "5 GHz 2", "Not reported 1"],
    status: ["Active 1", "Idle 2", "Offline 1"],
  })
  // A filter does not count against itself.
  expect(menus(toggled(NO_FILTERS, "unit", choice("A2")))).toEqual({
    unit: ["Hall 1", "Attic 2", "Not reported 1"],
    kind: ["Phone 1", "TV 1", "Not reported 0"],
    link: ["Wired 0", "5 GHz 2", "Not reported 0"],
    status: ["Active 0", "Idle 1", "Offline 1"],
  })
})

test("lists the Decos in the order of the flow", () => {
  const units = [
    unit("A1", "Hall", { main: true }),
    unit("A2", "Attic", { parent_mac: "A1" }),
    unit("A3", "Cellar", { parent_mac: "A1" }),
    unit("A4", "", { parent_mac: "A2" }),
  ]
  const [decos] = filterMenus(home([], units), [], NO_FILTERS)
  expect(decos.options.map((it) => it.label)).toEqual(["Hall", "Attic", "Deco", "Cellar"])
})

test("a chosen value stays when no device has it any more", () => {
  const filters: Filters = {
    unit: [choice("gone", "Garage")],
    kind: [choice("Camera")],
    link: [choice("MLO")],
    status: [],
  }
  const [decos, kinds, links] = filterMenus(mixed, devicesOf(mixed), filters)
  expect(decos.options.map((it) => it.label)).toEqual(["Hall", "Attic", "Garage", "Not reported"])
  expect(kinds.options.map((it) => it.label)).toEqual(["Camera", "Phone", "TV", "Not reported"])
  expect(links.options.map((it) => it.label)).toEqual(["Wired", "MLO", "5 GHz", "Not reported"])
})

test("a device counts as offline behind a Deco that is offline, as on Network", () => {
  const units = [unit("A1", "Hall", { main: true }), unit("A2", "Attic", { online: false })]
  const snap = { ...home([client("near"), client("far", { unit_mac: "A2", down_kbps: 900 })], units), units_reported: true }
  expect(devicesOf(snap).map((it) => [it.client.name, it.traits.status, it.down])).toEqual([
    ["near", "Idle", "Idle"],
    ["far", "Offline", "Offline"],
  ])
})
