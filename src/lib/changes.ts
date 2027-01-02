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
  unit_location: "Location of a Deco",
}

export function spotOf(change: Pick<SettingChange, "kind" | "target">): Spot {
  return change.target ? `${change.kind}:${change.target}` : (LISTS[change.kind] ?? change.kind)
}

export function spotLabel(spot: Spot): string {
  const kind = spot.split(":")[0]
  return Object.entries(SETTINGS).find(([setting]) => setting === kind)?.[1].label ?? LABELS[kind] ?? "A change"
}

/** Everything besides the switches that the app can change, for About Deco. An access point leaves out the second part. */
export const OTHER_CHANGES = ["Names of devices", "Mesh steering", "Location of a Deco", "Blocked devices"]
export const OTHER_ROUTER_CHANGES = ["Address reservations", "Static routes to private networks", "DPI / AI-QoS"]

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
