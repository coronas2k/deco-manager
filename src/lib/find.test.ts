import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { emptySnapshot } from "./empty-snapshot"
import { find } from "./find"

const recorded: UiSnapshot = { ...emptySnapshot(), ...JSON.parse(readFileSync("fixtures/snapshot.json", "utf8")) }
const home = (changes: Partial<UiSnapshot> = {}): UiSnapshot => ({ ...structuredClone(recorded), mode: "Router", ...changes })
const hits = (query: string, snap = home()) => find(snap, query).hits
const ids = (query: string, snap = home()) => hits(query, snap).map((it) => it.id)

const TABLET = "device:7E-A9-E3-BF-A7-16"

describe("what is found", () => {
  it("offers four entries before anything is typed", () => {
    expect(hits(" ").map((it) => [it.name, it.value])).toEqual([
      ["DNS", "1.1.1.1 · 9.9.9.9"],
      ["Address", "Dynamic IP · 203.0.113.42"],
      ["5 GHz channel", "48, 160 MHz"],
      ["Firmware", "Up to date"],
    ])
    expect(hits("", home({ mode: "AP", dns: "", wifi_bands: [] })).map((it) => it.name)).toEqual(["Firmware"])
  })

  it("finds a device by name, IP, MAC, type, link and Deco, ignoring case", () => {
    const study = recorded.units.find((it) => it.mac === recorded.clients[0].unit_mac)!.nickname
    for (const query of ["studio TABLET", "192.168.68.68", "7e-a9-e3", "tablet", "5 ghz", study]) {
      expect(ids(query)).toContain(TABLET)
    }
    expect(hits("studio tablet")[0]).toMatchObject({ value: "19 Mbps, 192.168.68.68", opens: { kind: "device", key: "7E-A9-E3-BF-A7-16" } })
    const offline = { ...recorded.clients[0], online: false, ip: "" }
    expect(hits("studio", home({ clients: [offline] }))[0].value).toBe("Offline")
  })

  it("finds a Deco by name, model, IP and MAC", () => {
    const { mac } = recorded.units[0]
    for (const query of ["main hall", "BE63", "192.168.68.1", mac.toLowerCase()]) expect(ids(query)).toContain(`deco:${mac}`)
    expect(hits("main hall")[0]).toMatchObject({ name: "Main Hall Deco", value: "BE63, 192.168.68.1", opens: { kind: "deco", key: mac } })
  })

  it("finds a setting by its label and by its value", () => {
    const upnp = { kind: "setting", section: "local", row: "upnp" }
    expect(hits("upnp")[0].opens).toEqual(upnp)
    expect(ids("cloudflare")).toEqual(["setting:doh"])
    expect(ids("channel 48")).toEqual(["setting:band-1"])
  })

  it("finds the entry of a list by its name and address, but not by every cell", () => {
    expect(hits("wireguard").map((it) => [it.id, it.value])).toEqual([
      ["list:ports:0", "Port forwarding"],
      ["setting:ports", "1, WireGuard"],
    ])
    expect(hits("lab subnet")[0].opens).toEqual({ kind: "list", section: "local", list: "routes" })
    expect(ids("10.20.0.0")).toEqual(["list:routes:0"])
    expect(ids("de-ad-be-ef")).toEqual(["list:blocked:0"])
    expect(ids("enabled")).toEqual([])
  })

  it("does not find what an access point leaves out", () => {
    expect(ids("lab subnet", home({ mode: "AP" }))).toEqual([])
    expect(ids("static routes", home({ mode: "AP" }))).toEqual(["setting:router-local"])
  })

  it("says when nothing matches, also without data", () => {
    expect(find(home(), "zzz")).toEqual({ hits: [], total: 0 })
    expect(find(emptySnapshot(), "zzz").total).toBe(0)
  })
})

describe("the order", () => {
  it("puts names before the rest, and in both devices, Decos, settings and lists", () => {
    const clients = [
      { ...recorded.clients[0], mac: "1", name: "Phone", kind: "", interface: "", unit_mac: "", ip: "10.9.9.9" },
      { ...recorded.clients[0], mac: "2", name: "x-10.9", kind: "", interface: "", unit_mac: "", ip: "" },
    ]
    const units = [{ ...recorded.units[0], nickname: "10.9", mac: "3" }]
    const snap = home({
      clients,
      units,
      dns: "10.9.0.1",
      port_forwarding: [{ ...recorded.port_forwarding[0], name: "rule 10.9" }],
      reservations: [{ name: "Printer", ip: "10.9.0.7", mac: "" }],
    })
    expect(ids("10.9", snap)).toEqual([
      "device:2",
      "deco:3",
      "list:ports:0",
      "device:1",
      "setting:dns",
      "setting:ports",
      "list:reservations:0",
    ])
  })

  it("shows seven and counts all", () => {
    const clients = Array.from({ length: 19 }, (_, i) => ({ ...recorded.clients[0], mac: `${i}`, name: `Lamp ${i}` }))
    const found = find(home({ clients }), "lamp")
    expect(found.hits).toHaveLength(7)
    expect(found.total).toBe(19)
  })

  it("has each hit once, also when a device is there twice", () => {
    const clients = [recorded.clients[0], recorded.clients[0]]
    expect(ids("studio", home({ clients })).filter((it) => it === TABLET)).toHaveLength(1)
  })
})
