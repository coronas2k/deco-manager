import { describe, expect, it } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { emptySnapshot } from "./empty-snapshot"
import {
  bandSignals,
  countLabel,
  decoSpeech,
  deviceRate,
  deviceSpeech,
  flowOf,
  isShort,
  linksInUse,
  linkWord,
  NO_DECO,
  orderOf,
  pathTo,
  readHome,
} from "./flow"

const unit = (mac: string, parent_mac = "", changes: Partial<UiUnit> = {}): UiUnit => ({
  mac, parent_mac, nickname: mac, model: "BE63", ip: "", hardware: "", signal: "5 GHz 3", online: true, main: false,
  depth: 0, firmware: "", need_upgrade: false, new_version: "", cpu: null, mem: null, down_kbps: 1000, up_kbps: 100, ...changes,
})
const client = (mac: string, down_kbps = 0, changes: Partial<UiClient> = {}): UiClient => ({
  mac, name: mac, kind: "tv", ip: "", down_kbps, up_kbps: 0, interface: "band5", online: true,
  internet_paused: false, enable_priority: false, unit_mac: "a", ...changes,
})
const snap = (units: UiUnit[], clients: UiClient[] = [], changes: Partial<UiSnapshot> = {}): UiSnapshot => ({
  ...emptySnapshot(), units, clients, units_reported: true, clients_reported: true, ...changes,
})
const main = unit("a", "", { main: true })
const homeOf = (clients: UiClient[], units = [main]) => readHome(snap(units, clients))
const keys = (clients: UiClient[]) => clients.map((it) => it.mac).join(" ")
const decos = (units: UiUnit[], changes: Partial<UiSnapshot> = {}) => readHome(snap(units, [], changes)).decos

describe("the Decos", () => {
  it("stand depth first, each behind its parent", () => {
    const all = decos([main, unit("b", "a"), unit("c", "a"), unit("d", "b")])
    expect(all.map((it) => `${it.key}<${it.parent ?? ""}@${it.level}`)).toEqual(["a<@1", "b<a@2", "d<b@3", "c<a@2"])
  })
  it("join the main Deco when their parent is unknown, empty, themselves or a loop", () => {
    const all = decos([main, unit("b", "gone"), unit("c"), unit("d", "d"), unit("e", "f"), unit("f", "e")])
    expect(all.map((it) => it.key).sort()).toEqual(["a", "b", "c", "d", "e", "f"])
    expect(all.filter((it) => ["b", "c", "d"].includes(it.key)).map((it) => it.parent)).toEqual(["a", "a", "a"])
    // What the picture guesses is not said as a fact.
    expect(all.filter((it) => ["b", "c", "d"].includes(it.key)).map((it) => it.through)).toEqual([undefined, undefined, undefined])
  })
  it("find their parent and their devices however the address is written", () => {
    const home = readHome(snap([unit("AA", "", { main: true }), unit("BB", "aa")], [client("x", 0, { unit_mac: " bb" })]))
    expect(home.decos[1].through?.mac).toBe("AA")
    expect(home.decoOf(home.clients[0])).toBe("BB")
  })
  it("draw a line for each level that goes on", () => {
    const all = decos([main, unit("b", "a"), unit("c", "a"), unit("d", "b")])
    expect(all.map((it) => it.lines)).toEqual([[false], [false, true], [false, true, false], [false, false]])
  })
  it("are indented four levels at most, one of them for a router", () => {
    const chain = [main, unit("b", "a"), unit("c", "b"), unit("d", "c"), unit("e", "d")]
    expect(decos(chain).map((it) => it.level)).toEqual([1, 2, 3, 4, 4])
    expect(decos(chain)[3].lines).toEqual([false, false, false, true])
    expect(decos(chain, { mode: "AP" }).map((it) => it.level)).toEqual([2, 3, 4, 4, 4])
  })
  it("take the first one as the main Deco when none says so", () => {
    expect(decos([unit("a"), unit("b", "a")]).map((it) => it.main)).toEqual([true, false])
  })
  it("use the sum of their devices only when a satellite reports no speed", () => {
    const still = { down_kbps: 0, up_kbps: 0 }
    const clients = [client("x", 500, { unit_mac: "b" }), client("y", 300)]
    const home = readHome(snap([{ ...main, ...still }, unit("b", "a", still)], clients))
    expect(home.decos.map((it) => [it.down, it.summed])).toEqual([[0, false], [500, true]])
  })
  it("are not shown when they were not reported", () => {
    expect(decos([main], { units_reported: false })).toEqual([])
  })
  it("give the path", () => {
    expect(pathTo(homeOf([], [main, unit("b", "a", { nickname: "" })]), "b")).toEqual(["a", "Deco"])
    expect(pathTo(homeOf([]), NO_DECO)).toEqual([])
  })
})

describe("the devices", () => {
  const order = (clients: UiClient[], before?: ReturnType<typeof orderOf>) => orderOf(homeOf(clients), before)
  const places = (it: ReturnType<typeof orderOf>, key = "a") => it.groups.get(key)

  it("put the busy ones first, by download, upload and name", () => {
    const clients = [client("idle"), client("off", 9, { online: false }), client("z", 5), client("u", 5, { up_kbps: 1 }), client("b", 7), client("a2", 5)]
    expect(places(order(clients))).toEqual({ top: ["b", "u", "a2", "z"], rest: ["idle", "off"] })
  })
  it("show eight, and count the others", () => {
    const clients = Array.from({ length: 12 }, (_, i) => client(`c${i}`, 100 - i))
    const home = homeOf([...clients, client("idle"), client("off", 0, { online: false })])
    const flow = flowOf(home, orderOf(home))
    expect(flow.decos[0].top).toHaveLength(8)
    expect(countLabel(flow.decos[0].rest)).toBe("4 more active, 1 idle, 1 offline")
    expect(isShort(flow)).toBe(false)
    expect(flow.busiest).toBe(100)
  })
  it("keep their places while the same ones are online", () => {
    const before = order([client("x", 9), client("y", 5), client("z")])
    const after = order([client("x", 0), client("y", 50), client("z", 99)], before)
    expect(places(after)).toEqual({ top: ["x", "y", "z"], rest: [] })
  })
  it("stay behind the count when eight are shown", () => {
    const eight = Array.from({ length: 8 }, (_, i) => client(`c${i}`, 100 - i))
    const after = order([...eight, client("late", 999)], order([...eight, client("late")]))
    expect(places(after)).toEqual({ top: eight.map((it) => it.mac), rest: ["late"] })
  })
  it("are sorted again when another one is online, and without an earlier order", () => {
    const before = order([client("x", 9), client("y", 5)])
    const now = [client("x", 1), client("y", 5)]
    expect(places(order(now, before))?.top).toEqual(["x", "y"])
    expect(places(order([...now, client("new")], before))?.top).toEqual(["y", "x"])
    expect(places(order(now))?.top).toEqual(["y", "x"])
  })
  it("follow a device to another Deco", () => {
    const units = [main, unit("b", "a")]
    const before = orderOf(homeOf([client("x", 1), client("y", 2)], units))
    const after = orderOf(homeOf([client("x", 1, { unit_mac: "b" }), client("y", 2)], units), before)
    expect([places(after)?.top, places(after, "b")?.top]).toEqual([["y"], ["x"]])
  })
  it("without a known Deco stand in a group of their own", () => {
    const home = homeOf([client("x", 1, { unit_mac: "" }), client("y", 2, { unit_mac: "gone" }), client("z")])
    const flow = flowOf(home, orderOf(home))
    expect([keys(flow.loose.top), keys(flow.decos[0].rest)]).toEqual(["y x", "z"])
  })
  it("are offline behind a Deco that is offline", () => {
    const home = homeOf([client("x", 5)], [{ ...main, online: false }])
    expect(home.clients[0].online).toBe(false)
  })
  it("lose none of 200 on 10 Decos in 4 levels", () => {
    const units = Array.from({ length: 10 }, (_, i) => unit(`u${i}`, i ? `u${(i - 1) >> 1}` : "", { main: i === 0 }))
    const clients = Array.from({ length: 200 }, (_, i) => client(`c${i}`, i % 2 ? i : 0, { unit_mac: `u${i % 10}` }))
    const home = readHome(snap(units, clients))
    const { decos: groups } = flowOf(home, orderOf(home))
    expect(Math.max(...groups.map((it) => it.deco.level))).toBe(4)
    expect(new Set(groups.flatMap((it) => [...it.top, ...it.rest]).map((it) => it.mac)).size).toBe(200)
  })
})

describe("words", () => {
  it("say what a device does", () => {
    const rate = (changes: Partial<UiClient>) => deviceRate(client("x", 0, changes)).text
    expect(rate({ down_kbps: 25_000 })).toBe("25 Mbps")
    expect(rate({})).toBe("Idle")
    expect(rate({ up_kbps: 5 })).toBe("0 kbps")
    expect(rate({ down_kbps: -1 })).toBe("- -")
    expect(rate({ internet_paused: true })).toBe("Paused")
    expect(rate({ internet_paused: true, online: false, down_kbps: 9 })).toBe("Offline")
  })
  it("name a device and a Deco for a screen reader", () => {
    expect(deviceSpeech(client("TV", 25_000, { interface: "wired", up_kbps: 310 }))).toBe("TV, wired, 25 Mbps down, 310 kbps up")
    expect(deviceSpeech(client("", -1, { interface: "" }))).toBe("Unknown device, no rate")
    const [first, study] = decos([main, unit("Study", "a", { down_kbps: 52_000, need_upgrade: true })])
    expect(decoSpeech(study, 5, false)).toBe("Study, online, strong link, connected through a, 52 Mbps down, 5 devices, update ready")
    expect(decoSpeech(first, 1, true)).toBe("a, was online, main Deco, 1.0 Mbps down, 1 device")
    const [, off] = decos([main, unit("Loft", "a", { online: false })])
    expect(decoSpeech(off, null, false)).toBe("Loft, offline, connected through a")
  })
  it("name the link and its levels", () => {
    expect(["", "5 GHz 0", "5 GHz 1", "2.4 GHz 1 · 5 GHz 2", "5 GHz 3 · 6 GHz 1"].map(linkWord)).toEqual(["", "", "Weak link", "Good link", "Strong link"])
    expect(bandSignals("2.4 GHz 2 · 6 GHz 5")).toEqual([["2.4 GHz", "2 of 3"], ["6 GHz", "5"]])
  })
  it("count the links in use", () => {
    const on = ["band2_4", "wired", "band5", "band5_1", "zigbee", ""].map((it, i) => client(`${i}`, 0, { interface: it }))
    expect(linksInUse([...on, client("off", 0, { interface: "mlo", online: false })])).toEqual([
      { label: "Wired", count: 1 }, { label: "5 GHz", count: 2 }, { label: "2.4 GHz", count: 1 }, { label: "Zigbee", count: 1 },
    ])
  })
})
