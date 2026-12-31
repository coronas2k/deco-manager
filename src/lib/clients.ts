import type { UiBlockedClient } from "~/bindings/UiBlockedClient"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { connLabel, kindLabel } from "~/lib/format"
import { clientKey } from "~/lib/overview"

export const SORTS = [
  { key: "name", label: "Name" },
  { key: "kind", label: "Type" },
  { key: "link", label: "Connection" },
  { key: "ip", label: "IP address" },
  { key: "mac", label: "MAC address" },
  { key: "down", label: "Download" },
  { key: "up", label: "Upload" },
] as const
export type SortKey = (typeof SORTS)[number]["key"]
export type Sort = { key: SortKey; descending: boolean }

export type Status = "all" | "online" | "offline"
export type Filter = { text: string; unit: string; status: Status }
export const NO_FILTER: Filter = { text: "", unit: "", status: "all" }

export const clientName = (client: { name: string }) => client.name || "Unknown device"
/** The router writes the address of the same Deco in different ways. */
export const sameMac = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase()

/** The most interesting value comes first: names from A, rates from the highest. */
export const firstSort = (key: SortKey): Sort => ({ key, descending: key === "down" || key === "up" })

const names = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" })

/** An address as a number. What is not an address comes after all addresses. */
function ipValue(ip: string): number {
  const parts = ip.split(".").map((part) => (/^\d{1,3}$/.test(part) ? Number(part) : Number.NaN))
  if (parts.length !== 4 || !parts.every((part) => part <= 255)) return Number.MAX_SAFE_INTEGER
  return parts.reduce((value, part) => value * 256 + part, 0)
}

/** An offline client has no rate, whatever the last one was. */
const rate = (client: UiClient, kbps: number) => (client.online ? kbps : -1)

const COMPARE: Record<SortKey, (a: UiClient, b: UiClient) => number> = {
  name: (a, b) => names.compare(clientName(a), clientName(b)),
  kind: (a, b) => names.compare(kindLabel(a.kind), kindLabel(b.kind)),
  link: (a, b) => names.compare(connLabel(a.interface), connLabel(b.interface)),
  ip: (a, b) => ipValue(a.ip) - ipValue(b.ip),
  mac: (a, b) => names.compare(a.mac, b.mac),
  down: (a, b) => rate(a, a.down_kbps) - rate(b, b.down_kbps),
  up: (a, b) => rate(a, a.up_kbps) - rate(b, b.up_kbps),
}

function sorted(clients: UiClient[], sort: Sort): UiClient[] {
  const compare = COMPARE[sort.key]
  const sign = sort.descending ? -1 : 1
  return clients.sort((a, b) => sign * compare(a, b) || COMPARE.name(a, b))
}

function contains(text: string, values: string[]): boolean {
  const wanted = text.trim().toLowerCase()
  return !wanted || values.some((value) => value.toLowerCase().includes(wanted))
}

/** The Deco with this address. A client without one belongs to no Deco. */
export function unitOf(snap: UiSnapshot, mac: string): UiUnit | undefined {
  return mac.trim() ? snap.units.find((unit) => sameMac(unit.mac, mac)) : undefined
}

/** The list can be narrowed to one Deco only when there is a choice between two. */
export function canFilterByUnit(snap: UiSnapshot): boolean {
  return snap.units.length > 1 && snap.clients.some((client) => client.unit_mac)
}

export type ClientGroups = {
  online: UiClient[]
  offline: UiClient[]
  blocked: UiBlockedClient[]
  shown: number
  total: number
}

export function clientGroups(snap: UiSnapshot, filter: Filter, sort: Sort): ClientGroups {
  // A second entry with the same address would be the same row twice.
  const clients = [...new Map(snap.clients.map((client) => [clientKey(client), client])).values()]
  // A Deco that left the network cannot be chosen any more.
  const unit = canFilterByUnit(snap) ? (unitOf(snap, filter.unit)?.mac ?? "") : ""
  const shown = clients.filter(
    (client) =>
      (!unit || sameMac(client.unit_mac, unit)) &&
      (filter.status === "all" || client.online === (filter.status === "online")) &&
      contains(filter.text, [
        clientName(client),
        client.ip,
        client.mac,
        kindLabel(client.kind),
        connLabel(client.interface),
      ]),
  )
  const onlyText = !unit && filter.status === "all"
  return {
    online: sorted(shown.filter((client) => client.online), sort),
    offline: sorted(shown.filter((client) => !client.online), sort),
    blocked: onlyText
      ? snap.blocked_clients.filter((it) => contains(filter.text, [clientName(it), it.mac, kindLabel(it.kind)]))
      : [],
    shown: shown.length,
    total: clients.length,
  }
}
