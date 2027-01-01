import type { Unit } from "~/data"

/** Space at the left and right of the page. */
const PAD = 56
const PANEL = 320

export interface Wire {
  path: string
  kind: "live" | "plain" | "off" | "down"
}
export interface Label {
  unit: string
  x: number
  y: number
}
export interface ColumnsPlan {
  /** Width of the Internet column, and of the router column where there is one. */
  one: number
  column: number
  gap: number
  /** Room above the boxes for connectors that pass other Decos. */
  rise: number
  tight: boolean
  wires: Wire[]
  labels: Label[]
}

/** Internet and router take less room when the Decos need it. */
function lead(page: number, units: number, ap: boolean): number {
  const width = page - PAD
  const roomy = ap ? 272 : 136
  return width >= 1000 && (width - roomy) / units >= 210 ? roomy : ap ? 172 : 100
}

/** Columns where every Deco gets at least 175px, otherwise the tree. */
export const fitsColumns = (width: number, page: number, units: number, ap: boolean) =>
  width > 720 && (page - PAD - lead(page, units, ap)) / units >= 175

export function planColumns(options: {
  width: number
  page: number
  units: readonly Unit[]
  ap: boolean
  down: boolean
  panel: boolean
  isOn: (unit: Unit) => boolean
}): ColumnsPlan {
  const { units, ap } = options
  const width = options.page - PAD - (options.panel && options.width >= 1180 ? PANEL : 0)
  const leading = lead(options.page, units.length, ap)
  const one = ap ? leading / 2 : leading
  const gap = leading > 100 && leading !== 172 ? 36 : 22
  const pitch = (width - leading + gap) / units.length

  // A connector that passes other Decos gets a track of its own, the longest one on top.
  const place = (id: string | null) => units.findIndex((it) => it.id === id)
  const span = (unit: Unit) => place(unit.id) - place(unit.parent)
  const far = units.slice(1).filter((it) => span(it) !== 1).sort((a, b) => span(a) - span(b))
  const rise = Math.max(0, far.length - 1) * 24
  const left = (unit: Unit | string) => leading + place(typeof unit === "string" ? unit : unit.id) * pitch
  const y = 68 + rise
  const r = 10

  const wires: Wire[] = []
  const labels: Label[] = []
  const main = units[0]
  const from = ap ? one + 40 : 40
  if (ap) wires.push({ path: `M40 ${y}H${one}`, kind: "plain" })
  wires.push({ path: `M${from} ${y}H${left(main)}`, kind: options.down ? "down" : "live" })
  if (left(main) - (ap ? one : 0) >= 120) labels.push({ unit: main.id, x: (from + left(main)) / 2, y })

  for (const unit of units.slice(1)) {
    const a = left(unit.parent!) + 40
    const b = left(unit)
    const kind = options.isOn(unit) ? "live" : "off"
    if (span(unit) === 1) {
      const shared = units.filter((it) => it.parent === unit.parent).length > 1
      wires.push({ path: `M${a} ${y}H${b}`, kind })
      labels.push({ unit: unit.id, x: (a + b) / 2 + (shared ? 12 : 0), y })
      continue
    }
    const start = a + 22
    const end = b - 22
    const top = y - 50 - far.indexOf(unit) * 24
    wires.push({
      path: `M${a} ${y}H${start - r}Q${start} ${y} ${start} ${y - r}V${top + r}Q${start} ${top} ${start + r} ${top}H${end - r}Q${end} ${top} ${end} ${top + r}V${y - r}Q${end} ${y} ${end + r} ${y}H${b}`,
      kind,
    })
    labels.push({ unit: unit.id, x: (start + end) / 2, y: top })
  }
  return { one, column: pitch - gap, gap, rise, tight: pitch - gap - 40 < 190, wires, labels }
}
