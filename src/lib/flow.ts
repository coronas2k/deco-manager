import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { clientName } from "~/lib/clients"
import { connLabel, rateLabel } from "~/lib/format"
import { linkLevel, type MeshNode, meshNodes, meshTree } from "~/lib/mesh"
import { isAccessPoint } from "~/lib/mode"
import { clientKey } from "~/lib/overview"
import { unitKey, unitRates } from "~/lib/units"

// What Network shows. Columns and Tree both draw this, so they cannot differ.
// docs/specifications/ui/05-screens.md, "Network", and C-08 and C-09 in 04-components.md.

/** The key of the group for devices without a known Deco. No Deco has an empty key. */
export const NO_DECO = ""
/** Each Deco shows its busiest devices. All others stand behind a count. */
const TOP = 8
/** A Deco further away than this stands in the tree where its parent does. */
const LEVELS = 4

export type Deco = {
  key: string
  unit: UiUnit
  /** The first Deco. All others hang on it. */
  main: boolean
  /** Where it hangs in the picture. Null for the main Deco. */
  parent: string | null
  /** The Deco that it says it is connected through. Undefined when nobody knows. */
  through: UiUnit | undefined
  /** How far it is indented in the tree, from 1. */
  level: number
  /** One step per level: does the line of that level go on below this Deco? */
  lines: boolean[]
  down: number | null
  up: number | null
  /** The speed is the sum of its devices, because it reports none. */
  summed: boolean
}

export type Home = {
  decos: Deco[]
  clients: UiClient[]
  /** The key of the Deco that a device belongs to, or `NO_DECO`. */
  decoOf: (client: UiClient) => string
}

const plain = (mac: string) => mac.trim().toLowerCase()

export const decoName = (unit: { nickname: string }) => (unit.nickname.trim() ? unit.nickname : "Deco")

/** "Good link" is the word of the new layout for what the old one calls "Medium link". */
export const linkWord = (signal: string) => linkLevel(signal).replace("Medium", "Good")

/** The Decos in the order of the flow, and every device once. */
export function readHome(snap: UiSnapshot): Home {
  const units = new Map(snap.units_reported ? snap.units.map((unit) => [unitKey(unit), unit]) : [])
  // The router writes the address of the same Deco in different ways.
  const alike = new Map([...units.values()].map((unit) => [{ ...unit, mac: plain(unit.mac), parent_mac: plain(unit.parent_mac) }, unit]))
  const unitAt = (node: MeshNode) => alike.get(node.unit)!
  const nodes = meshNodes(meshTree([...alike.keys()]).root)
  const byMac = new Map([...alike].filter(([it]) => it.mac).map(([it, unit]) => [it.mac, unit]))

  const first = isAccessPoint(snap) ? 1 : 0
  const levels = nodes.map((node) => Math.min(node.column + first, LEVELS))
  const decos = nodes.map((node, i): Deco => {
    const unit = unitAt(node)
    const through = byMac.get(plain(unit.parent_mac))
    return {
      key: unitKey(unit),
      unit,
      main: node.parent === null,
      parent: node.parent && unitKey(unitAt(node.parent)),
      through: through === unit ? undefined : through,
      level: levels[i],
      lines: linesAt(levels, i),
      ...unitRates(snap, unit),
    }
  })

  const clients = new Map<string, UiClient>()
  for (const client of snap.clients_reported ? snap.clients : []) {
    // The Decos are read more often than their devices. Nothing is online behind a Deco that is not.
    const online = client.online && byMac.get(plain(client.unit_mac))?.online !== false
    clients.set(clientKey(client), online === client.online ? client : { ...client, online })
  }
  const decoOf = (client: UiClient) => {
    const unit = byMac.get(plain(client.unit_mac))
    return unit ? unitKey(unit) : NO_DECO
  }
  return { decos, clients: [...clients.values()], decoOf }
}

/** The line of a level goes on if another Deco stands on it before the tree comes back further left. */
function linesAt(levels: number[], at: number): boolean[] {
  return Array.from({ length: levels[at] }, (_, i) => {
    const next = levels.slice(at + 1).find((level) => level <= i + 1)
    return next === i + 1
  })
}

/** The names from the main Deco to this one. */
export function pathTo(home: Home, key: string): string[] {
  const deco = home.decos.find((it) => it.key === key)
  return deco ? [...(deco.parent === null ? [] : pathTo(home, deco.parent)), decoName(deco.unit)] : []
}

// The devices of a Deco

/** Busy, idle and offline: three words for one device. */
export const isBusy = (client: UiClient) => client.online && (client.down_kbps > 0 || client.up_kbps > 0)

const names = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" })
const rank = (client: UiClient) => (isBusy(client) ? 0 : client.online ? 1 : 2)
const byTraffic = (a: UiClient, b: UiClient) =>
  rank(a) - rank(b) ||
  (rank(a) === 0 ? b.down_kbps - a.down_kbps || b.up_kbps - a.up_kbps : 0) ||
  names.compare(clientName(a), clientName(b))

/** The keys of the devices of one Deco: always on screen, and behind the count. */
type Places = { top: string[]; rest: string[] }
export type Order = { online: Set<string>; groups: Map<string, Places> }

/**
 * Where each device stands. While the same devices are online, they keep the places they had `before`,
 * so that rows do not jump: one that falls silent stays, one that starts joins the end.
 */
export function orderOf(home: Home, before?: Order): Order {
  const online = new Set(home.clients.filter((it) => it.online).map(clientKey))
  const same = before?.online.size === online.size && [...online].every((key) => before.online.has(key))
  const groups = new Map<string, Places>()
  for (const key of [...home.decos.map((it) => it.key), NO_DECO]) {
    const sorted = home.clients.filter((it) => home.decoOf(it) === key).sort(byTraffic)
    const had = (same && before?.groups.get(key)) || { top: [], rest: [] }
    groups.set(key, placesOf(sorted, had))
  }
  return { online, groups }
}

function placesOf(sorted: UiClient[], had: Places): Places {
  const keys = sorted.map(clientKey)
  const here = new Set(keys)
  const top = had.top.filter((key) => here.has(key))
  const room = Math.max(TOP - top.length, 0)
  const starts = sorted.filter(isBusy).map(clientKey).filter((key) => !top.includes(key))
  top.push(...starts.slice(0, room))
  const rest = had.rest.filter((key) => here.has(key) && !top.includes(key))
  rest.push(...keys.filter((key) => !top.includes(key) && !rest.includes(key)))
  return { top, rest }
}

export type Group = { key: string; top: UiClient[]; rest: UiClient[] }
export type DecoGroup = Group & { deco: Deco }
export type Flow = { decos: DecoGroup[]; loose: Group; /** The largest download on the page. */ busiest: number }

export function flowOf(home: Home, order: Order): Flow {
  const byKey = new Map(home.clients.map((it) => [clientKey(it), it]))
  const group = (key: string): Group => {
    const places = order.groups.get(key)
    const clients = (keys: string[] = []) => keys.flatMap((it) => byKey.get(it) ?? [])
    return { key, top: clients(places?.top), rest: clients(places?.rest) }
  }
  return {
    decos: home.decos.map((deco) => ({ deco, ...group(deco.key) })),
    loose: group(NO_DECO),
    busiest: Math.max(1, ...home.clients.filter((it) => it.online).map((it) => it.down_kbps)),
  }
}

/** The counts are open at first when everything is short. The window must be high enough too. */
export const isShort = (flow: Flow) => flow.decos.every((it) => it.top.length + it.rest.length <= TOP)

/** "18 more active, 14 idle, 1 offline" */
export function countLabel(rest: UiClient[]): string {
  const count = (wanted: number) => rest.filter((it) => rank(it) === wanted).length
  const parts: [number, string][] = [[count(0), "more active"], [count(1), "idle"], [count(2), "offline"]]
  return parts.filter(([n]) => n > 0).map(([n, word]) => `${n} ${word}`).join(", ")
}

// Words

export const NO_RATE = "- -"

/** What stands at the right of a device: a word, or its download. `quiet` when it is a word. */
export function deviceRate(client: UiClient): { text: string; quiet: boolean } {
  const word = !client.online
    ? "Offline"
    : client.internet_paused
      ? "Paused"
      : client.down_kbps < 0
        ? NO_RATE
        : isBusy(client)
          ? ""
          : "Idle"
  return { text: word || rateLabel(client.down_kbps), quiet: word !== "" }
}

/** The upload of a device that shows a rate. Empty when there is none. */
export const deviceUp = (client: UiClient) =>
  client.up_kbps > 0 && !deviceRate(client).quiet ? rateLabel(client.up_kbps) : ""

/** What a screen reader says for a device. */
export function deviceSpeech(client: UiClient): string {
  const { text, quiet } = deviceRate(client)
  const link = connLabel(client.interface)
  const up = deviceUp(client)
  return [
    clientName(client),
    link === "Wired" ? "wired" : link,
    text === NO_RATE ? "no rate" : quiet ? text.toLowerCase() : `${text} down`,
    up && `${up} up`,
  ]
    .filter(Boolean)
    .join(", ")
}

/** What a screen reader says for a Deco. `devices` is null when they were not reported. */
export function decoSpeech(deco: Deco, devices: number | null, past: boolean): string {
  const { unit } = deco
  return [
    decoName(unit),
    `${past ? "was " : ""}${unit.online ? "online" : "offline"}`,
    deco.main ? "main Deco" : unit.online && linkWord(unit.signal).toLowerCase(),
    !deco.main && deco.through && `connected through ${decoName(deco.through)}`,
    unit.online && deco.down !== null && deco.down >= 0 && `${rateLabel(deco.down)} down`,
    devices !== null && `${devices} ${devices === 1 ? "device" : "devices"}`,
    unit.need_upgrade && "update ready",
  ]
    .filter(Boolean)
    .join(", ")
}

const LINKS = ["Wired", "MLO", "6 GHz", "5 GHz", "2.4 GHz"]

/** The links that online devices use, and by how many. */
export function linksInUse(clients: UiClient[]): { label: string; count: number }[] {
  const counts = new Map<string, number>()
  for (const client of clients) {
    const label = connLabel(client.interface)
    if (client.online && label) counts.set(label, (counts.get(label) ?? 0) + 1)
  }
  const others = [...counts.keys()].filter((label) => !LINKS.includes(label)).sort()
  return [...LINKS, ...others].flatMap((label) => ({ label, count: counts.get(label) ?? 0 })).filter((it) => it.count > 0)
}

/** "3 of 3" for each band. A level above 3 is shown alone, because nobody knows how many there are. */
export const bandSignals = (signal: string): [band: string, level: string][] =>
  [...signal.matchAll(/([\d.]+ GHz) (\d+)/g)].map(([, band, level]) => [band, Number(level) > 3 ? level : `${level} of 3`])
