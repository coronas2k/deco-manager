import type { UiUnit } from "~/bindings/UiUnit"

export type MeshNode = {
  unit: UiUnit
  children: MeshNode[]
  parent: MeshNode | null
  /** Position on the map. Column 0 is the internet. */
  column: number
  row: number
}

export type Mesh = { root: MeshNode | null; columns: number; rows: number }

/** Who is connected through whom. Broken or missing parents count as the main Deco. */
export function meshTree(units: UiUnit[]): Mesh {
  const main = units.find((unit) => unit.main) ?? units[0]
  if (!main) return { root: null, columns: 1, rows: 1 }

  const byMac = new Map<string, UiUnit>()
  for (const unit of units) {
    if (unit.mac && !byMac.has(unit.mac)) byMac.set(unit.mac, unit)
  }
  const parents = new Map<UiUnit, UiUnit>()
  for (const unit of units) {
    if (unit !== main) parents.set(unit, byMac.get(unit.parent_mac) ?? main)
  }
  for (const unit of parents.keys()) {
    if (isInLoop(unit, parents)) parents.set(unit, main)
  }

  let columns = 1
  let rows = 1
  const place = (unit: UiUnit, parent: MeshNode | null, column: number, row: number): MeshNode => {
    columns = Math.max(columns, column + 1)
    const node: MeshNode = { unit, children: [], parent, column, row }
    for (const child of units) {
      if (parents.get(child) !== unit) continue
      const childRow = node.children.length === 0 ? row : rows++
      node.children.push(place(child, node, column + 1, childRow))
    }
    return node
  }
  return { root: place(main, null, 1, 0), columns, rows }
}

function isInLoop(unit: UiUnit, parents: Map<UiUnit, UiUnit>): boolean {
  const seen = new Set<UiUnit>()
  for (let at = parents.get(unit); at && !seen.has(at); at = parents.get(at)) {
    if (at === unit) return true
    seen.add(at)
  }
  return false
}

export function meshNodes(node: MeshNode | null): MeshNode[] {
  return node ? [node, ...node.children.flatMap(meshNodes)] : []
}

/** The strongest band decides. No level means that nothing was reported. */
export function linkLevel(signal: string): string {
  const levels = [...signal.matchAll(/GHz (\d+)/g)].map((match) => Number(match[1]))
  const best = Math.max(0, ...levels)
  if (best === 0) return ""
  return best === 1 ? "Weak link" : best === 2 ? "Medium link" : "Strong link"
}
