import type { Setting } from "~/bindings/Setting"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiWifiBand } from "~/bindings/UiWifiBand"
import { addressIn, formatTimestamp, kindLabel, rateLabel, speedLabel } from "~/lib/format"
import { latencyLabel, profileCaption, ruleLabel, speedTestState } from "~/lib/information"
import { isAccessPoint, modeLabel } from "~/lib/mode"
import { SETTINGS } from "~/lib/setting-names"

/** The element ids of the sections on the page. `router` exists only for an access point. */
export type SectionId = "wifi" | "internet" | "local" | "security" | "decos" | "router" | "this-app" | "log"
export type ListId = "leases" | "reservations" | "ports" | "routes" | "profiles" | "access" | "blocked"

export type Row = {
  /** Unique on the page. */
  id: string
  label: string
  /** What stands at the right. Never empty: a missing value is "Not reported". A new line starts where it has one. */
  value: string
  caption?: string
  /** What the copy button copies. */
  copy?: string
  /** Has a switch. */
  setting?: Setting
  /** Opens the page of this list. Left out when there are no entries and none can be added. */
  list?: ListId
  /** Opens the page for the apps with priority. */
  apps?: boolean
  /** Has more than one switch below it, or a form. */
  control?: "guest" | "mlo" | "eco" | "qos"
}
export type Section = { id: SectionId; title: string; text?: string; rows: Row[] }
export type Column = {
  title: string
  /** A name may wrap. An address or a port may not. */
  wraps?: boolean
  /** Find looks for it, as for the name in the first column. */
  address?: boolean
}
/** `count` also tells why there are no rows. */
export type ListPage = { title: string; count: string; columns: Column[]; rows: string[][] }

const MISSING = "Not reported"
const or = (text: string, missing = MISSING) => (text.trim() ? text : missing)
const joined = (parts: (string | false)[]) => parts.filter((part) => part && part.trim()).join(", ")

// The lists

const NAME: Column = { title: "Name", wraps: true }
const IP: Column = { title: "IP", address: true }
const MAC: Column = { title: "MAC", address: true }
const STATUS: Column = { title: "Status" }

type List = { label: string; columns: Column[]; read: (snap: UiSnapshot) => { reported: boolean; rows: string[][] } }

const device = (name: string) => or(name, "Unknown device")
const named = (it: { name: string; kind: string; mac: string }) => [device(it.name), or(kindLabel(it.kind)), or(it.mac)]
const status = (enabled: boolean | null) => or(ruleLabel(enabled), "—")

const LISTS: Record<ListId, List> = {
  leases: {
    label: "Address leases",
    columns: [NAME, IP, MAC, { title: "Lease" }],
    read: (snap) => ({
      reported: snap.dhcp_leases_reported,
      rows: snap.dhcp_leases.map((it) => [device(it.name), or(it.ip), or(it.mac), or(it.lease_time)]),
    }),
  },
  reservations: {
    label: "Address reservations",
    columns: [NAME, IP, MAC],
    read: (snap) => ({
      reported: snap.reservations_reported,
      rows: snap.reservations.map((it) => [device(it.name), or(it.ip), or(it.mac)]),
    }),
  },
  ports: {
    label: "Port forwarding",
    columns: [{ title: "Service", wraps: true }, { title: "Protocol" }, { title: "External" }, { title: "Internal", address: true }, STATUS],
    read: (snap) => ({
      reported: snap.port_forwarding_reported,
      rows: snap.port_forwarding.map((it) => [
        or(it.name),
        or(it.protocol),
        or(it.external_port),
        or([it.internal_ip, it.internal_port].filter(Boolean).join(":")),
        status(it.enabled),
      ]),
    }),
  },
  routes: {
    label: "Static routes",
    columns: [NAME, { title: "Network", address: true }, { title: "Gateway", address: true }, { title: "Interface" }, STATUS],
    read: (snap) => ({
      reported: snap.static_routes_reported,
      rows: snap.static_routes.map((it) => [
        or(it.name),
        or([it.network, it.mask].filter(Boolean).join(" / ")),
        or(it.gateway),
        or(it.interface),
        status(it.enabled),
      ]),
    }),
  },
  profiles: {
    label: "Parental profiles",
    columns: [NAME, { title: "State" }, { title: "Limits", wraps: true }],
    read: (snap) => ({
      reported: snap.parental_reported,
      rows: snap.parental_profiles.map((it) => [
        or(it.name, "Unnamed profile"),
        it.internet_blocked ? "Paused" : "Active",
        or(profileCaption(it), "None"),
      ]),
    }),
  },
  access: {
    label: "Access control list",
    columns: [NAME, { title: "Type" }, MAC],
    read: (snap) => ({ reported: snap.access_control_list_reported, rows: snap.access_control_list.map(named) }),
  },
  blocked: {
    label: "Blocked devices",
    columns: [NAME, { title: "Type" }, MAC],
    read: (snap) => ({ reported: snap.blocked_clients_reported, rows: snap.blocked_clients.map(named) }),
  },
}

export function listPage(id: ListId, snap: UiSnapshot): ListPage {
  const { label, columns, read } = LISTS[id]
  const { reported, rows } = read(snap)
  const count = !reported ? MISSING : rows.length === 0 ? "None" : rows.length === 1 ? "1 entry" : `${rows.length} entries`
  return { title: label, count, columns, rows: reported ? rows : [] }
}

function listRow(id: ListId, snap: UiSnapshot): Row {
  const { title, count, rows } = listPage(id, snap)
  const grows = id === "reservations" || id === "routes"
  if (rows.length === 0) return { id, label: title, value: count, list: grows && count !== MISSING ? id : undefined }
  const only = rows.length === 1 && rows[0][0] !== MISSING
  return { id, label: title, value: only ? `1, ${rows[0][0]}` : String(rows.length), list: id }
}

// The values

function bandRow(band: UiWifiBand, index: number, snap: UiSnapshot): Row {
  const value = joined([
    band.channel.trim() && `Channel ${band.channel}`,
    band.width.replace(/(\d)MHz/, "$1 MHz"),
    band.ssid !== snap.ssid && band.ssid,
    band.enabled === false && "Off",
    band.guest_on === true && (band.guest_ssid.trim() ? `Guest ${band.guest_ssid}` : "Guest on"),
  ])
  // Two bands can have the same label.
  return { id: `band-${index}`, label: or(band.label, "Band"), value: or(value) }
}

/** Down and up in one value. Nothing was reported when both are missing. */
function pair(down: number | null, up: number | null, label: (kbps: number) => string): string {
  if (down === null && up === null) return ""
  const half = (kbps: number | null) => (kbps === null ? "—" : label(kbps))
  return `${half(down)} down, ${half(up)} up`
}

function speedTest(snap: UiSnapshot): Pick<Row, "value" | "caption"> {
  const state = speedTestState(snap)
  if (state === "unknown") return { value: MISSING }
  if (state === "none") return { value: "No result", caption: "Run a speed test in the TP-Link Deco app." }
  return {
    value: joined([pair(snap.speed_down, snap.speed_up, speedLabel), latencyLabel(snap.speed_ping)]),
    caption: joined([formatTimestamp(snap.speed_when_unix), snap.speed_score !== null && `score ${snap.speed_score} of 60`]),
  }
}

function firmware(snap: UiSnapshot): Pick<Row, "value" | "caption"> {
  if (!snap.units_reported || snap.units.length === 0) return { value: MISSING }
  const updates = snap.units.filter((unit) => unit.need_upgrade)
  if (updates.length === 0) return { value: "Up to date" }
  const line = (unit: (typeof updates)[number]) =>
    `${or(unit.nickname, "Deco")} ${unit.new_version.trim() ? `can update to ${unit.new_version}` : "can be updated"}`
  return { value: updates.map(line).join("\n"), caption: "Install it from the TP-Link Deco app." }
}

/** Only here the Deco counts 1024 Kbps as 1 Mbps. */
const lineLabel = (kbps: number) => rateLabel((kbps / 1024) * 1000)

const INTERNET: Record<string, string> = { online: "Online", offline: "Offline" }

/** A row, and when it is there. Without a word: always. */
type Part = Row & { only?: "router" | "access point" }

/**
 * The sections with values from the Deco, in the order of the page. What only a router has is left
 * out for an access point, and named in the last section. `waiting` is the setting of a change that
 * waits for the user: its row stays, because only that row can clear it.
 */
export function settingSections(snap: UiSnapshot, waiting?: Setting): Section[] {
  const accessPoint = isAccessPoint(snap)
  const text = (id: string, label: string, value: string, only?: Part["only"]): Part => ({ id, label, value: or(value), only })
  const address = (id: string, label: string, value: string, only?: Part["only"]): Part => ({
    ...text(id, label, value, only),
    copy: addressIn(value) || undefined,
  })
  const change = (setting: Setting, value: string): Part => ({
    ...text(setting, SETTINGS[setting].label, value, SETTINGS[setting].routerOnly ? "router" : undefined),
    setting,
  })
  const list = (id: ListId, only?: Part["only"]): Part => ({ ...listRow(id, snap), only })
  /** An access point may still tell which router and which DNS it uses itself. */
  const ifReported = (value: string) => (accessPoint && !value.trim() ? "router" : undefined)

  const wifi: Part[] = [
    ...(snap.wifi_bands.length > 0
      ? snap.wifi_bands.map((band, index) => bandRow(band, index, snap))
      : [text("bands", "Bands", "")]),
    text("name", "Name", snap.ssid),
    { ...text("guest", "Guest network", snap.guest), control: "guest" },
    text("iot", "IoT network", snap.iot),
    { ...text("mlo", "Multi-link (MLO)", snap.mlo), control: "mlo" },
    change("fast_roaming", snap.fast_roaming),
    change("beamforming", snap.beamforming),
    ...(snap.eco_mode ? [{ ...text("eco", "ECO mode", snap.eco_mode), control: "eco" } satisfies Part] : []),
  ]
  const internet: Part[] = [
    text("status", "Status", INTERNET[snap.internet] ?? ""),
    address("wan", "Address", snap.wan, "router"),
    address("gateway", "Gateway", snap.gateway, ifReported(snap.gateway)),
    text("dns", "DNS", snap.dns, ifReported(snap.dns)),
    address("ipv6", "IPv6", snap.ipv6, "router"),
    text("doh", "DNS over HTTPS", snap.doh, "router"),
    { id: "speed-test", label: "Last speed test", ...speedTest(snap) },
    text("wan-port", "Fixed WAN port", snap.fixed_wan_port),
    text("mac-clone", "MAC clone", snap.mac_clone, "router"),
    text("iptv", "IPTV / VLAN", snap.iptv_vlan, "router"),
    text("ddns", "DDNS", snap.ddns, "router"),
    { ...text("qos", "QoS bandwidth", pair(snap.qos_down, snap.qos_up, lineLabel), "router"), control: "qos" },
    { ...text("dpi", "DPI / AI-QoS", snap.dpi_qos, "router"), apps: Boolean(snap.dpi_qos.trim()) },
    text("backup", "Internet backup", snap.internet_backup, "router"),
    text("vpn", "VPN client", snap.vpn_client, "router"),
  ]
  const local: Part[] = [
    text("network", "Network", snap.network_name),
    text("mode", "Mode", modeLabel(snap)),
    // The Deco still reports the address and the range of its time as a router.
    address("deco-address", "Deco address", snap.units.find((unit) => unit.main)?.ip ?? "", "access point"),
    text("lan", "Router address", snap.lan_config || snap.lan, "router"),
    text("range", "Address range", snap.dhcp_pool, "router"),
    change("upnp", snap.upnp),
    change("sip_alg", snap.sip_alg),
    list("leases", "router"),
    list("reservations", "router"),
    list("ports", "router"),
    list("routes", "router"),
  ]
  const security: Part[] = [
    change("client_isolation", snap.client_isolation),
    text("quality", "Network quality", snap.network_quality),
    text("homeshield", "HomeShield", snap.homeshield, "router"),
    text("parental", "Parental controls", snap.parental, "router"),
    text("family-time", "Family Time", snap.family_time, "router"),
    text("family-care", "Family Care", snap.family_care, "router"),
    list("profiles", "router"),
    text("access-control", "Access control", snap.access_control),
    list("access"),
    list("blocked"),
  ]
  const decos: Part[] = [
    change("led_power", snap.led_schedule && (snap.led_schedule.startsWith("Off") ? "Off" : "On")),
    change("night_mode", snap.led_schedule),
    text("restart", "Scheduled restart", snap.reboot_schedule),
    text("auto-update", "Auto-update", snap.auto_update),
    { id: "firmware", label: "Firmware", ...firmware(snap) },
    text("backhaul", "Wireless backhaul", snap.wireless_link),
    ...(snap.monthly_report || waiting === "monthly_report" ? [change("monthly_report", snap.monthly_report)] : []),
    text("time", "System time", snap.timezone),
  ]

  const here = accessPoint ? "access point" : "router"
  const shown = (parts: Part[]): Row[] =>
    parts
      .filter((it) => !it.only || it.only === here || (it.setting !== undefined && it.setting === waiting))
      .map(({ only: _, ...row }) => row)
  const sections: Section[] = [
    { id: "wifi", title: "Wi-Fi", rows: shown(wifi) },
    { id: "internet", title: accessPoint ? "WAN port" : "Internet", rows: shown(internet) },
    { id: "local", title: accessPoint ? "Access point" : "Local network", rows: shown(local) },
    { id: "security", title: "Security", rows: shown(security) },
    { id: "decos", title: "Decos", rows: shown(decos) },
  ]
  if (!accessPoint) return sections
  const leftOut = (id: string, label: string, parts: Part[]): Row => ({
    id,
    label,
    value: parts
      .filter((it) => it.only === "router")
      .map((it) => it.label)
      .join(", "),
  })
  return [
    ...sections,
    {
      id: "router",
      title: "Done by your router",
      text: "This Deco works as an access point, so these are set in the router it is connected to.",
      rows: [
        leftOut("router-internet", "Internet", internet),
        leftOut("router-local", "Local network", local),
        leftOut("router-security", "Security", security),
      ],
    },
  ]
}
