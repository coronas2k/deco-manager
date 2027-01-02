import type { SettingChange } from "~/bindings/SettingChange"
import { SETTINGS } from "~/lib/setting-names"

/**
 * The place on the screen that a change belongs to. Its result is told there, and only there it can be cleared,
 * besides the top of Settings. A switch has its own; all changes of one list share one.
 */
export type Spot = string

const LISTS: Record<string, Spot> = {
  reservation_add: "reservations",
  reservation_edit: "reservations",
  reservation_remove: "reservations",
  route_add: "routes",
  route_edit: "routes",
  route_remove: "routes",
  client_block: "blocked",
  client_unblock: "blocked",
  app_qos_off: "apps",
  app_qos_modes: "apps",
}

/** What a change is called, by the first part of its spot. The router settings have their own names. */
const LABELS: Record<string, string> = {
  reservations: "Address reservations",
  routes: "Static routes",
  blocked: "Blocked devices",
  apps: "DPI / AI-QoS",
  client_name: "Name of a device",
  client_mesh: "Mesh steering of a device",
  client_isolated: "Client isolation of a device",
  client_priority: "High priority of a device",
  client_link: "Fixed Deco and band of a device",
  unit_location: "Location of a Deco",
  guest_power: "Guest network",
  guest_time: "Guest time limit",
  guest_isolation: "Guest isolation",
  guest_limit: "Guest speed limit",
  mlo: "Multi-link (MLO)",
  eco_mode: "ECO mode",
  qos_rates: "QoS bandwidth",
}

export function spotOf(change: Pick<SettingChange, "kind" | "target">): Spot {
  return change.target ? `${change.kind}:${change.target}` : (LISTS[change.kind] ?? change.kind)
}

export function spotLabel(spot: Spot): string {
  const kind = spot.split(":")[0]
  return Object.entries(SETTINGS).find(([setting]) => setting === kind)?.[1].label ?? LABELS[kind] ?? "A change"
}

/** Everything besides the switches that the app can change, for About Deco. An access point leaves out the second part. */
export const OTHER_CHANGES = [
  "Guest network",
  "Multi-link (MLO)",
  "ECO mode",
  "Names of devices",
  "Mesh steering",
  "Fixed Deco and band of a device",
  "Blocked devices",
  "Location of a Deco",
]
export const OTHER_ROUTER_CHANGES = [
  "Client isolation of a device",
  "High priority of a device",
  "QoS bandwidth",
  "DPI / AI-QoS",
  "Address reservations",
  "Static routes to private networks",
]

const digits = (mac: string) => mac.replace(/[^0-9a-f]/gi, "").toUpperCase()
/** The Deco writes the same address in more than one way. */
export const sameMac = (one: string, other: string) => digits(one) !== "" && digits(one) === digits(other)

const PLACES: Record<string, string> = {
  bedroom: "Bedroom",
  hallway: "Hallway",
  kitchen: "Kitchen",
  living_room: "Living room",
  master_bedroom: "Master bedroom",
  office: "Office",
  study: "Study",
  basement: "Basement",
  family_room: "Family room",
  study_room: "Study room",
}
/** The places that the Deco takes, as it writes them, and their names. */
export const places = Object.entries(PLACES)
export const placeLabel = (place: string) => PLACES[place] ?? place

/** What a page sends so that this entry gets another priority: it swaps with the entry that has it. */
export function withPriority<T extends { priority: string }>(modes: T[], index: number, priority: string): T[] {
  const was = modes[index].priority
  return modes.map((it, at) => (at === index ? { ...it, priority } : it.priority === priority ? { ...it, priority: was } : it))
}

/** How long the guest network may stay on, in seconds. */
export const guestTimes: [string, string][] = [
  ["3600", "1 hour"],
  ["14400", "4 hours"],
  ["86400", "1 day"],
  ["-1", "No limit"],
]

const BANDS: Record<string, string> = { band2_4: "2.4 GHz", band5: "5 GHz", band5_1: "5 GHz", band5_2: "5 GHz (2)", band6: "6 GHz" }
/** "5 GHz + 6 GHz". A band that is not known keeps the name that the Deco gives it. */
export const bandsLabel = (bands: string[]) => bands.map((it) => BANDS[it] ?? it).join(" + ")
/** Every choice of two bands or more, as the Deco orders them. */
export function bandChoices(bands: string[]): string[][] {
  const all = bands.reduce<string[][]>((sets, band) => [...sets, ...sets.map((set) => [...set, band])], [[]])
  return all.filter((set) => set.length > 1)
}

/** What somebody typed in Mbps, in the Kbps of the router. 0 for no number: the Rust side then says what is needed. */
export function typedKbps(text: string, perMbps: 1000 | 1024): number {
  const typed = Number(text.trim().replace(",", ".") || "x")
  return Number.isFinite(typed) ? Math.min(Math.max(Math.round(typed * perMbps), 0), 2 ** 30) : 0
}
/** As it stands in the form. Empty when it is not set. */
export const inMbps = (kbps: number, perMbps: 1000 | 1024) => (kbps > 0 ? String(Number((kbps / perMbps).toFixed(2))) : "")
