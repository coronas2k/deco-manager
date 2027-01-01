import { lead } from "~/lib/columns"

// Where the columns and their connectors stand: docs/specifications/ui/04-components.md, "Columns".

const BOX = 40
/** From a box to where a connector turns up or down. */
const TURN = 22
const CORNER = 10
const TRACK = 24
/** A shorter connector has no room for its speed. */
const LABEL_FROM = 80
/** A row with less room shows only the name and the download. */
const ROW_MIN = 190

export type Wire = {
  /** The Deco at its far end. Null between Internet and the router. */
  to: string | null
  path: string
  kind: "live" | "plain" | "off" | "down"
  /** Where its speed stands. Null when there is no room. */
  label: { x: number; y: number } | null
}
export type Plan = {
  /** The width of Internet, and of the router where there is one. */
  lead: number
  column: number
  gap: number
  /** Room above the boxes for connectors that pass other Decos. */
  rise: number
  tight: boolean
  wires: Wire[]
}

/** `decos` are in the order of the flow: each one stands somewhere after its parent. */
export function planColumns(now: {
  width: number
  decos: { key: string; parent: string | null; online: boolean }[]
  accessPoint: boolean
  internet: string
}): Plan {
  const { decos, accessPoint } = now
  const many = Math.max(decos.length, 1)
  const before = lead(now.width, many, accessPoint)
  const one = accessPoint ? before / 2 : before
  const gap = one > 100 ? 36 : 22
  const pitch = (now.width - before + gap) / many
  const column = pitch - gap

  const left = (at: number) => before + at * pitch
  const places = decos.map((deco, at) => ({ deco, at, from: decos.findIndex((it) => it.key === deco.parent) }))
  // Each connector that passes other Decos gets a track of its own, the longest one on top.
  const far = places.filter((it) => it.from >= 0 && it.at - it.from > 1).sort((a, b) => a.at - a.from - (b.at - b.from))
  const rise = Math.max(0, far.length - 1) * TRACK
  const y = 68 + rise

  const straight = (to: string | null, kind: Wire["kind"], x1: number, x2: number, shift = 0): Wire => ({
    to,
    kind,
    path: `M${x1} ${y}H${x2}`,
    label: to !== null && x2 - x1 >= LABEL_FROM ? { x: (x1 + x2) / 2 + shift, y } : null,
  })
  const wires = places.map((place): Wire => {
    const { deco, at, from } = place
    if (from < 0) {
      const kind = !deco.online ? "off" : now.internet === "offline" ? "down" : now.internet === "online" ? "live" : "plain"
      return straight(deco.key, kind, (accessPoint ? one : 0) + BOX, left(at))
    }
    const kind = deco.online ? "live" : "off"
    const track = far.indexOf(place)
    // A track that leaves from the same box needs the start of this line.
    const shared = far.some((it) => it.from === from)
    if (track < 0) return straight(deco.key, kind, left(from) + BOX, left(at), shared ? TURN / 2 : 0)
    const start = left(from) + BOX + TURN
    const end = left(at) - TURN
    const top = y - 50 - track * TRACK
    const r = CORNER
    return {
      to: deco.key,
      kind,
      path:
        `M${start - TURN} ${y}H${start - r}Q${start} ${y} ${start} ${y - r}V${top + r}Q${start} ${top} ${start + r} ${top}` +
        `H${end - r}Q${end} ${top} ${end} ${top + r}V${y - r}Q${end} ${y} ${end + r} ${y}H${end + TURN}`,
      label: { x: (start + end) / 2, y: top },
    }
  })
  if (accessPoint) wires.unshift(straight(null, "plain", BOX, one))
  return { lead: one, column, gap, rise, tight: column - BOX < ROW_MIN, wires }
}
