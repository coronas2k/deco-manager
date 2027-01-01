import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { clientName, unitOf } from "~/lib/clients"
import { connLabel, kindLabel, rateLabel } from "~/lib/format"
import { meshNodes, meshTree } from "~/lib/mesh"
import { clientKey } from "~/lib/overview"
import { unitKey } from "~/lib/units"

// The table of Devices: docs/specifications/ui/05-screens.md, "Devices".

export const COLUMNS = [
  { key: "name", label: "Name" },
  { key: "unit", label: "Deco" },
  { key: "link", label: "Link" },
  { key: "ip", label: "IP address" },
  { key: "mac", label: "MAC address" },
  { key: "down", label: "Download" },
  { key: "up", label: "Upload" },
] as const
export type SortKey = (typeof COLUMNS)[number]["key"]
/** `turned` is the other way round than a column sorts at first. */
export type Sort = { key: SortKey; turned: boolean }

const isRate = (key: SortKey) => key === "down" || key === "up"
/** Words start from A, rates from the highest. */
export const descending = (sort: Sort) => isRate(sort.key) !== sort.turned

const unitName = (unit: UiUnit) => unit.nickname.trim() || "Deco"

const NOT_REPORTED = "Not reported"
const LINKS = ["Wired", "MLO", "6 GHz", "5 GHz", "2.4 GHz"]
const STATUSES = ["Active", "Idle", "Offline"]

export type FilterKey = "unit" | "kind" | "link" | "status"
/** The label stays with the choice, for a Deco that left the network. */
export type Choice = { value: string; label: string }
export type Filters = Record<FilterKey, Choice[]>
export const NO_FILTERS: Filters = { unit: [], kind: [], link: [], status: [] }
export const filtered = (filters: Filters) => Object.values(filters).some((choices) => choices.length > 0)

export type Device = {
  key: string
  client: UiClient
  /** What the four filters look at. A value that the Deco did not give is "Not reported". */
  traits: Record<FilterKey, string>
  unitName: string
  /** What the two columns of rates show. */
  down: string
  up: string
  /** Stands back in the table: nothing goes through it now. */
  quiet: boolean
}

export function devicesOf(snap: UiSnapshot): Device[] {
  // A second entry with the same address would be the same row twice.
  const clients = new Map(snap.clients.map((client) => [clientKey(client), client]))
  return [...clients].map(([key, client]) => {
    const unit = unitOf(snap, client.unit_mac)
    const busy = client.online && (client.down_kbps > 0 || client.up_kbps > 0)
    const word = !client.online
      ? "Offline"
      : client.internet_paused
        ? "Paused"
        : client.down_kbps === 0 && client.up_kbps === 0
          ? "Idle"
          : ""
    return {
      key,
      client,
      traits: {
        unit: unit ? unitKey(unit) : NOT_REPORTED,
        kind: kindLabel(client.kind) || NOT_REPORTED,
        link: connLabel(client.interface).trim() || NOT_REPORTED,
        status: client.online ? (busy ? "Active" : "Idle") : "Offline",
      },
      unitName: unit ? unitName(unit) : NOT_REPORTED,
      down: word || rateLabel(client.down_kbps),
      up: word ? "—" : rateLabel(client.up_kbps),
      quiet: word !== "" || !busy,
    }
  })
}

// Sorting

const texts = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" })

/** Null when the router gave no address, or something else in its place. */
function ipValue(ip: string): number | null {
  const parts = ip.trim().split(".")
  if (parts.length !== 4 || !parts.every((part) => /^\d{1,3}$/.test(part) && Number(part) <= 255)) return null
  return parts.reduce((value, part) => value * 256 + Number(part), 0)
}

/** What a column sorts by. Null stands for a missing value. */
function sortValue({ client, traits, unitName }: Device, key: SortKey): string | number | null {
  const known = (text: string) => (text === NOT_REPORTED ? null : text)
  switch (key) {
    case "name":
      return client.name.trim() || null
    case "unit":
      return known(unitName)
    case "link":
      return LINKS.includes(traits.link) ? LINKS.indexOf(traits.link) : known(traits.link)
    case "ip":
      return ipValue(client.ip)
    case "mac":
      return client.mac.trim() || null
    case "down":
    case "up": {
      const rate = key === "down" ? client.down_kbps : client.up_kbps
      return client.online && rate >= 0 ? rate : null
    }
  }
}

/** Numbers before texts: a link that the app does not know follows the known ones. */
function compare(a: string | number, b: string | number): number {
  if (typeof a === "number" && typeof b === "number") return a - b
  if (typeof a === "string" && typeof b === "string") return texts.compare(a, b)
  return typeof a === "number" ? -1 : 1
}

/** Missing values come last in both directions, and offline devices after them when sorting by a rate. */
export function sortDevices(devices: Device[], sort: Sort): Device[] {
  const sign = descending(sort) ? -1 : 1
  const last = (device: Device, value: string | number | null) =>
    isRate(sort.key) && !device.client.online ? 2 : value === null ? 1 : 0
  return devices
    .map((device) => {
      const value = sortValue(device, sort.key)
      return { device, value, last: last(device, value) }
    })
    .sort(
      (a, b) =>
        a.last - b.last ||
        (a.value !== null && b.value !== null ? sign * compare(a.value, b.value) : 0) ||
        texts.compare(clientName(a.device.client), clientName(b.device.client)),
    )
    .map((it) => it.device)
}

export type Order = { occasion: Occasion; online: Set<string>; keys: string[] }
/** A new one comes with every press that lets rows change places: on a header, a filter or Refresh. */
export type Occasion = { sort: Sort }

/**
 * The order of all devices, also of those that the filters hide. It stays until there is a
 * new occasion or other devices are online, so that rows do not jump on a refresh.
 */
export function nextOrder(before: Order | undefined, devices: Device[], occasion: Occasion): Order {
  const online = new Set(devices.filter((it) => it.client.online).map((it) => it.key))
  const stays =
    before !== undefined &&
    before.occasion === occasion &&
    before.online.size === online.size &&
    [...online].every((key) => before.online.has(key))
  if (!stays) return { occasion, online, keys: sortDevices(devices, occasion.sort).map((it) => it.key) }
  const now = new Set(devices.map((it) => it.key))
  return { occasion, online, keys: [...new Set([...before.keys.filter((key) => now.has(key)), ...now])] }
}

// Filters

/** Whether a device passes all filters, or all but one. */
export const passes = (device: Device, filters: Filters, except?: FilterKey) =>
  (Object.keys(filters) as FilterKey[]).every(
    (key) =>
      key === except || filters[key].length === 0 || filters[key].some((choice) => choice.value === device.traits[key]),
  )

export type Option = Choice & { count: number }
export type Filter = { key: FilterKey; title: string; options: Option[] }

/** The four filters. Each choice says how many devices it gives together with the other filters. */
export function filterMenus(snap: UiSnapshot, devices: Device[], filters: Filters): Filter[] {
  const menu = (key: FilterKey, title: string, offered: Choice[]): Filter => {
    const counts = new Map<string, number>()
    for (const device of devices) {
      if (passes(device, filters, key)) counts.set(device.traits[key], (counts.get(device.traits[key]) ?? 0) + 1)
    }
    // What is chosen stays, or nobody could take it back.
    const all = new Map([...filters[key], ...offered].map((choice) => [choice.value, choice]))
    const order = [...offered, ...filters[key]].map((choice) => choice.value)
    const last = (value: string) => Number(value === NOT_REPORTED)
    const values = [...new Set(order)].sort((a, b) => last(a) - last(b))
    return { key, title, options: values.map((value) => ({ ...all.get(value)!, count: counts.get(value) ?? 0 })) }
  }
  const same = (value: string): Choice => ({ value, label: value })
  /** The values that occur, with those that are chosen, so that they keep their place. */
  const present = (key: FilterKey) => [
    ...new Set([...devices.map((it) => it.traits[key]), ...filters[key].map((it) => it.value)]),
  ]
  const unknown = devices.some((it) => it.traits.unit === NOT_REPORTED) ? [same(NOT_REPORTED)] : []
  const place = (link: string) => (LINKS.includes(link) ? LINKS.indexOf(link) : LINKS.length)
  return [
    menu("unit", "Deco", [
      ...meshNodes(meshTree(snap.units).root).map(({ unit }) => ({
        value: unitKey(unit),
        label: unitName(unit),
      })),
      ...unknown,
    ]),
    menu("kind", "Type", present("kind").sort(texts.compare).map(same)),
    menu("link", "Link", present("link").sort((a, b) => place(a) - place(b) || texts.compare(a, b)).map(same)),
    menu("status", "Status", STATUSES.map(same)),
  ]
}

/** Adds the choice, or takes it back. */
export function toggled(filters: Filters, key: FilterKey, { value, label }: Choice): Filters {
  const rest = filters[key].filter((choice) => choice.value !== value)
  return { ...filters, [key]: rest.length < filters[key].length ? rest : [...rest, { value, label }] }
}
