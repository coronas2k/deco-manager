import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { emptySnapshot } from "./empty-snapshot"
import { type ListId, listPage, type SectionId, settingSections } from "./settings-rows"

const recorded: UiSnapshot = { ...emptySnapshot(), ...JSON.parse(readFileSync("fixtures/snapshot.json", "utf8")) }
const home = (changes: Partial<UiSnapshot> = {}): UiSnapshot => ({ ...structuredClone(recorded), mode: "Router", ...changes })
const nothing = (changes: Partial<UiSnapshot> = {}): UiSnapshot => ({ ...emptySnapshot(), ...changes })

const section = (snap: UiSnapshot, id: SectionId) => settingSections(snap).find((it) => it.id === id)!
const rows = (snap: UiSnapshot, id: SectionId) => section(snap, id).rows.map((it) => `${it.label}: ${it.value}`)
const row = (snap: UiSnapshot, id: string) => settingSections(snap).flatMap((it) => it.rows).find((it) => it.id === id)

describe("a router", () => {
  it("has five sections, and no row twice", () => {
    const sections = settingSections(home())
    expect(sections.map((it) => it.title)).toEqual(["Wi-Fi", "Internet", "Local network", "Security", "Decos"])
    const ids = sections.flatMap((it) => it.rows.map((row) => row.id))
    expect(new Set(ids).size).toBe(ids.length)
  })

  it("shows Wi-Fi in order", () => {
    expect(rows(home(), "wifi")).toEqual([
      "2.4 GHz: Channel 2, 40 MHz",
      "5 GHz: Channel 48, 160 MHz",
      "6 GHz: Channel 69, 320 MHz, Home Mesh 6Ghz",
      "Name: Home Mesh",
      "Guest network: Off · Home Mesh_Guest",
      "IoT network: Off · Home Mesh_IoT",
      "Multi-link (MLO): Off · Home Mesh_MLO · 5 GHz, 6 GHz",
      "Fast roaming: On",
      "Beamforming: On",
    ])
  })

  it("shows all 15 rows of Internet in order", () => {
    const all = rows(home(), "internet")
    expect(all.filter((it) => !it.startsWith("Last speed test"))).toEqual([
      "Status: Online",
      "Address: Dynamic IP · 203.0.113.42",
      "Gateway: 203.0.113.1",
      "DNS: 1.1.1.1 · 9.9.9.9",
      "IPv6: On · dynamic_ip · 2001:db8::42",
      "DNS over HTTPS: On · Cloudflare",
      "Fixed WAN port: Auto · Linked port 0 · 4 ports",
      "MAC clone: Off",
      "IPTV / VLAN: Off",
      "DDNS: Off",
      "QoS bandwidth: 2.5 Gbps down, 1.3 Gbps up",
      "DPI / AI-QoS: Off",
      "Internet backup: Off",
      "VPN client: Off",
    ])
    expect(all[6]).toBe("Last speed test: 942 Mbps down, 419 Mbps up, 12 ms")
    expect(all).toHaveLength(15)
  })

  it("shows the local network, Security and the Decos in order", () => {
    expect(rows(home(), "local")).toEqual([
      "Network: Not reported",
      "Mode: Router",
      "Router address: 192.168.68.1 · 255.255.252.0",
      "Address range: 192.168.68.50 – 192.168.71.250 · GW 192.168.68.1",
      "UPnP: On",
      "SIP helper: On",
      "Address leases: 1, Workstation ETH",
      "Address reservations: 1, Workstation ETH",
      "Port forwarding: 1, WireGuard",
      "Static routes: 1, Lab Subnet",
    ])
    expect(rows(home(), "security")).toEqual([
      "Client isolation: Off",
      "Network quality: Channels optimal · 3 alerts (upnp, wps, firmware ver)",
      "HomeShield: Web · IoT",
      "Parental controls: Kids",
      "Family Time: Off",
      "Family Care: No profiles",
      "Parental profiles: 1, Kids",
      "Access control: Block list · Guest isolated",
      "Access control list: 1, Workstation ETH",
      "Blocked devices: 1, Unknown Phone",
    ])
    expect(rows(home(), "decos").map((it) => it.split(":")[0])).toEqual([
      "Status light",
      "Night mode for the lights",
      "Scheduled restart",
      "Auto-update",
      "Firmware",
      "Wireless backhaul",
      "System time",
    ])
  })

  it("copies the address without the words around it", () => {
    const copied = settingSections(home()).flatMap((it) => it.rows.filter((row) => row.copy).map((row) => row.copy))
    expect(copied).toEqual(["203.0.113.42", "203.0.113.1", "2001:db8::42"])
  })

  it("is assumed for every mode that is not known", () => {
    for (const mode of ["", "Router", "FAP"]) expect(settingSections(home({ mode }))).toHaveLength(5)
  })
})

describe("values", () => {
  it("says what was not reported", () => {
    const snap = nothing()
    const values = settingSections(snap).flatMap((it) => it.rows)
    expect(values.every((it) => it.value === "Not reported")).toBe(true)
    expect(rows(snap, "wifi")[0]).toBe("Bands: Not reported")
    expect(values.some((it) => it.list || it.copy || it.caption)).toBe(false)
  })

  it("describes a band and leaves out what is missing", () => {
    const band = { label: "5 GHz", ssid: "Home", channel: "48", width: "160MHz", enabled: true, guest_ssid: "Visitors", guest_on: false }
    const value = (changes: object, ssid = "Home") => row(nothing({ ssid, wifi_bands: [{ ...band, ...changes }] }), "band-0")
    expect(value({})?.value).toBe("Channel 48, 160 MHz")
    expect(value({}, "Other")?.value).toBe("Channel 48, 160 MHz, Home")
    expect(value({ enabled: false, guest_on: true })?.value).toBe("Channel 48, 160 MHz, Off, Guest Visitors")
    expect(value({ channel: "", width: "", guest_ssid: " ", guest_on: true })?.value).toBe("Guest on")
    expect(value({ channel: "", width: "", enabled: null })?.value).toBe("Not reported")
    expect(value({ label: "" })?.label).toBe("Band")
  })

  it("tells a speed test, none and no answer apart", () => {
    const test = (changes: Partial<UiSnapshot>) => {
      const it = row(nothing(changes), "speed-test")!
      return [it.value, it.caption]
    }
    expect(test({})).toEqual(["Not reported", undefined])
    expect(test({ speedtest_label: "no result" })).toEqual(["No result", "Run a speed test in the TP-Link Deco app."])
    expect(test({ speed_down: 9000, speed_up: 0, speed_ping: 0 })).toEqual(["9.0 Mbps down, -- up", ""])
    expect(test({ speed_down: 942_000, speed_up: null, speed_ping: 11.6, speed_score: 60 })).toEqual([
      "942 Mbps down, — up, 12 ms",
      "score 60 of 60",
    ])
    expect(row(home(), "speed-test")?.caption).toMatch(/^Apr 1\d, .+, score 60 of 60$/)
  })

  it("names the Decos that can be updated", () => {
    const unit = { ...recorded.units[0], need_upgrade: false, new_version: "" }
    const firmware = (units: UiSnapshot["units"]) => row(nothing({ units, units_reported: true }), "firmware")!
    expect(firmware([unit]).value).toBe("Up to date")
    expect(firmware([unit]).caption).toBeUndefined()
    expect(firmware([]).value).toBe("Not reported")
    const two = firmware([
      { ...unit, nickname: "Loft", need_upgrade: true, new_version: "1.3.6" },
      { ...unit, nickname: "", need_upgrade: true },
    ])
    expect(two.value).toBe("Loft can update to 1.3.6\nDeco can be updated")
    expect(two.caption).toBe("Install it from the TP-Link Deco app.")
  })

  it("uses the plain address when the router gives no other", () => {
    expect(row(home({ lan_config: "", lan: "10.0.0.1" }), "lan")?.value).toBe("10.0.0.1")
  })

  it("shows half of a pair", () => {
    expect(row(home({ qos_up: null }), "qos")?.value).toBe("2.5 Gbps down, — up")
    expect(row(home({ qos_up: null, qos_down: null }), "qos")?.value).toBe("Not reported")
  })
})

describe("lists", () => {
  const ALL: [ListId, keyof UiSnapshot, keyof UiSnapshot][] = [
    ["leases", "dhcp_leases", "dhcp_leases_reported"],
    ["reservations", "reservations", "reservations_reported"],
    ["ports", "port_forwarding", "port_forwarding_reported"],
    ["routes", "static_routes", "static_routes_reported"],
    ["profiles", "parental_profiles", "parental_reported"],
    ["access", "access_control_list", "access_control_list_reported"],
    ["blocked", "blocked_clients", "blocked_clients_reported"],
  ]

  it("open only when there are entries, and count them", () => {
    for (const [id, entries, reported] of ALL) {
      const shown = (changes: Partial<UiSnapshot>) => {
        const it = row(home(changes), id)!
        return [it.value, it.list]
      }
      const one = (recorded[entries] as unknown[])[0]
      expect(shown({ [entries]: [one, one, one] })).toEqual(["3", id])
      expect(listPage(id, home({ [entries]: [one, one, one] })).rows).toHaveLength(3)
      // The first entry of these two can be added in the app.
      const grows = id === "reservations" || id === "routes"
      expect(shown({ [entries]: [] })).toEqual(["None", grows ? id : undefined])
      expect(shown({ [entries]: [], [reported]: false })).toEqual(["Not reported", undefined])
      expect(listPage(id, home({ [entries]: [] })).count).toBe("None")
      expect(listPage(id, home({ [entries]: [one, one] })).count).toBe("2 entries")
    }
  })

  it("have the columns of the specification", () => {
    const page = (id: ListId) => {
      const { title, columns, rows } = listPage(id, home())
      return [title, columns.map((it) => it.title), rows[0]]
    }
    expect(page("leases")).toEqual([
      "Address leases",
      ["Name", "IP", "MAC", "Lease"],
      ["Workstation ETH", "192.168.68.81", "20-43-A8-C7-62-2B", "12h"],
    ])
    expect(page("reservations")).toEqual([
      "Address reservations",
      ["Name", "IP", "MAC"],
      ["Workstation ETH", "192.168.68.81", "20-43-A8-C7-62-2B"],
    ])
    expect(page("ports")).toEqual([
      "Port forwarding",
      ["Service", "Protocol", "External", "Internal", "Status"],
      ["WireGuard", "UDP", "51820", "192.168.68.81:51820", "Enabled"],
    ])
    expect(page("routes")).toEqual([
      "Static routes",
      ["Name", "Network", "Gateway", "Interface", "Status"],
      ["Lab Subnet", "10.20.0.0 / 255.255.255.0", "192.168.68.254", "LAN", "Enabled"],
    ])
    expect(page("profiles")).toEqual([
      "Parental profiles",
      ["Name", "State", "Limits"],
      ["Kids", "Active", "2 devices · Filter: teen · Time limits, Bedtime"],
    ])
    expect(page("access")).toEqual(["Access control list", ["Name", "Type", "MAC"], ["Workstation ETH", "PC", "20-43-A8-C7-62-2B"]])
    expect(page("blocked")).toEqual(["Blocked devices", ["Name", "Type", "MAC"], ["Unknown Phone", "Phone", "DE-AD-BE-EF-00-11"]])
  })

  it("never have an empty cell", () => {
    const rule = { ...recorded.port_forwarding[0], name: "", protocol: "", enabled: null }
    const ports = home({ port_forwarding: [rule] })
    expect(listPage("ports", ports).rows[0]).toEqual(["Not reported", "Not reported", "51820", "192.168.68.81:51820", "—"])
    expect(row(ports, "ports")?.value).toBe("1")
    const profile = { ...recorded.parental_profiles[0], name: "", internet_blocked: true, client_count: 0, filter_level: "", time_limits_enabled: false, bed_time_enabled: false }
    expect(listPage("profiles", home({ parental_profiles: [profile] })).rows[0]).toEqual(["Unnamed profile", "Paused", "None"])
    const blocked = home({ blocked_clients: [{ name: "", kind: "", mac: "AA" }] })
    expect(listPage("blocked", blocked).rows[0]).toEqual(["Unknown device", "Not reported", "AA"])
    expect(row(blocked, "blocked")?.value).toBe("1, Unknown device")
  })
})

describe("an access point", () => {
  const ap = (changes: Partial<UiSnapshot> = {}) => home({ mode: "AP", gateway: "", dns: "", ...changes })
  const labels = (snap: UiSnapshot, id: SectionId) => section(snap, id).rows.map((it) => it.label)

  it("shows no value that only a router has", () => {
    const snap = ap()
    expect(settingSections(snap).map((it) => it.title)).toEqual([
      "Wi-Fi",
      "WAN port",
      "Access point",
      "Security",
      "Decos",
      "Done by your router",
    ])
    expect(labels(snap, "internet")).toEqual(["Status", "Last speed test", "Fixed WAN port"])
    expect(rows(snap, "local")).toEqual(["Network: Not reported", "Mode: Access point", "Deco address: 192.168.68.1"])
    expect(labels(snap, "security")).toEqual(["Network quality", "Access control", "Access control list", "Blocked devices"])
    expect(labels(snap, "wifi")).toEqual(labels(home(), "wifi"))
    expect(labels(snap, "decos")).toEqual(labels(home(), "decos"))
  })

  it("names what the router does", () => {
    expect(rows(ap(), "router")).toEqual([
      "Internet: Address, Gateway, DNS, IPv6, DNS over HTTPS, MAC clone, IPTV / VLAN, DDNS, QoS bandwidth, DPI / AI-QoS, Internet backup, VPN client",
      "Local network: Router address, Address range, UPnP, SIP helper, Address leases, Address reservations, Port forwarding, Static routes",
      "Security: Client isolation, HomeShield, Parental controls, Family Time, Family Care, Parental profiles",
    ])
  })

  it("shows the gateway and the DNS only if the Deco reports them", () => {
    expect(labels(ap({ gateway: "10.0.0.1", dns: "10.0.0.1" }), "internet").slice(0, 3)).toEqual(["Status", "Gateway", "DNS"])
  })

  it("keeps the row of a change that waits for the user, and no other", () => {
    const local = settingSections(ap(), "upnp").find((it) => it.id === "local")
    expect(local?.rows.map((it) => it.label)).toEqual(["Network", "Mode", "Deco address", "UPnP"])
  })
})
