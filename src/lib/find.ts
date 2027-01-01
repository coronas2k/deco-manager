import type { Setting } from "~/bindings/Setting"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { clientName, unitOf } from "~/lib/clients"
import { connLabel, kindLabel, rateLabel } from "~/lib/format"
import { clientKey } from "~/lib/overview"
import { type ListId, listPage, type SectionId, settingSections } from "~/lib/settings-rows"
import { unitKey } from "~/lib/units"

export type Target =
  | { kind: "device" | "deco"; key: string }
  | { kind: "setting"; section: SectionId; row: string }
  | { kind: "list"; section: SectionId; list: ListId }

export type Hit = { id: string; name: string; value: string; opens: Target }
/** `also` is what the hit is found by besides its name. */
type Entry = Hit & { also: string[] }

const LIMIT = 7

/** Everything in the last reading that can be found: devices, Decos, settings, entries of lists. */
function entries(snap: UiSnapshot, waiting?: Setting): Entry[] {
  // A second device with the same address would be the same row twice.
  const clients = [...new Map(snap.clients.map((it) => [clientKey(it), it])).values()]
  const sections = settingSections(snap, waiting)
  return [
    ...clients.map((it): Entry => {
      const key = clientKey(it)
      return {
        id: `device:${key}`,
        name: clientName(it),
        value: [it.online ? rateLabel(it.down_kbps) : "Offline", it.ip].filter(Boolean).join(", "),
        also: [it.ip, it.mac, kindLabel(it.kind), connLabel(it.interface), unitOf(snap, it.unit_mac)?.nickname ?? ""],
        opens: { kind: "device", key },
      }
    }),
    ...snap.units.map((it): Entry => {
      const key = unitKey(it)
      return {
        id: `deco:${key}`,
        name: it.nickname.trim() ? `${it.nickname} Deco` : "Deco",
        value: [it.model, it.ip].filter(Boolean).join(", ") || "Not reported",
        also: [it.model, it.ip, it.mac],
        opens: { kind: "deco", key },
      }
    }),
    ...sections.flatMap((section) =>
      section.rows.map((row): Entry => {
        // "5 GHz" alone does not say what about it.
        const channel = row.value.startsWith("Channel ")
        return {
          id: `setting:${row.id}`,
          name: channel ? `${row.label} channel` : row.label,
          value: channel ? row.value.slice("Channel ".length) : row.value,
          also: [row.value],
          opens: { kind: "setting", section: section.id, row: row.id },
        }
      }),
    ),
    ...sections.flatMap((section) =>
      section.rows.flatMap(({ list }) => {
        if (!list) return []
        const { title, columns, rows } = listPage(list, snap)
        return rows.map(
          (cells, index): Entry => ({
            id: `list:${list}:${index}`,
            name: cells[0],
            value: title,
            also: cells.filter((_, i) => columns[i].address),
            opens: { kind: "list", section: section.id, list },
          }),
        )
      }),
    ),
  ]
}

/** What is offered before anything is typed. An access point has no address. */
function suggested(all: Entry[]): Entry[] {
  const setting = (is: (it: Entry) => boolean) => all.find((it) => it.opens.kind === "setting" && is(it)) ?? []
  return [
    setting((it) => it.id === "setting:dns"),
    setting((it) => it.id === "setting:wan"),
    setting((it) => it.name === "5 GHz channel"),
    setting((it) => it.id === "setting:firmware"),
  ].flat()
}

/** The first hits, and how many there are. Hits in a name come before the others. */
export function find(snap: UiSnapshot, query: string, waiting?: Setting): { hits: Hit[]; total: number } {
  const all = entries(snap, waiting)
  const text = query.trim().toLowerCase()
  const has = (value: string) => value.toLowerCase().includes(text)
  const byName = all.filter((it) => has(it.name))
  const found = text ? [...byName, ...all.filter((it) => !has(it.name) && it.also.some(has))] : suggested(all)
  return { hits: found.slice(0, LIMIT), total: found.length }
}
