import { describe, expect, it } from "vitest"
import type { UiUnit } from "~/bindings/UiUnit"
import { linkLevel, meshNodes, meshTree } from "./mesh"

const unit = (mac: string, parent_mac = "", main = false) => ({ mac, parent_mac, main }) as UiUnit

/** Each unit as "mac<parent@column,row", in map order. */
const shape = (units: UiUnit[]) =>
  meshNodes(meshTree(units).root).map(
    ({ unit, parent, column, row }) => `${unit.mac}<${parent?.unit.mac ?? ""}@${column},${row}`,
  )

describe("meshTree", () => {
  it("is empty without units", () => {
    expect(meshTree([])).toEqual({ root: null, columns: 1, rows: 1 })
  })
  it("puts a chain in one row", () => {
    expect(shape([unit("a", "", true), unit("b", "a"), unit("c", "b")])).toEqual(["a<@1,0", "b<a@2,0", "c<b@3,0"])
  })
  it("gives every later sibling a row of its own", () => {
    const units = [unit("a", "", true), unit("b", "a"), unit("c", "a"), unit("d", "b"), unit("e", "b")]
    expect(shape(units)).toEqual(["a<@1,0", "b<a@2,0", "d<b@3,0", "e<b@3,1", "c<a@2,2"])
    expect(meshTree(units)).toMatchObject({ columns: 4, rows: 3 })
  })
  it("takes the first unit when none is main", () => {
    expect(shape([unit("a"), unit("b", "a")])).toEqual(["a<@1,0", "b<a@2,0"])
  })
  it("attaches unknown, empty and own parents to the main unit", () => {
    expect(shape([unit("a", "", true), unit("b", "gone"), unit("c"), unit("d", "d")])).toEqual([
      "a<@1,0",
      "b<a@2,0",
      "c<a@2,1",
      "d<a@2,2",
    ])
  })
  it("breaks loops and keeps every unit once", () => {
    const macs = shape([unit("a", "", true), unit("b", "c"), unit("c", "b"), unit("d", "c")]).map((it) => it[0])
    expect(macs.sort()).toEqual(["a", "b", "c", "d"])
  })
  it("keeps units without an address and main units that name a parent", () => {
    expect(shape([unit("a", "b", true), unit("b", "a"), unit(""), unit("")])).toHaveLength(4)
  })
  it("places 10 units", () => {
    const units = [unit("0", "", true), ...Array.from({ length: 9 }, (_, i) => unit(`${i + 1}`, `${Math.floor(i / 2)}`))]
    const nodes = meshNodes(meshTree(units).root)
    expect(nodes).toHaveLength(10)
    expect(new Set(nodes.map((node) => `${node.column},${node.row}`)).size).toBe(10)
  })
})

it("reads the link level from the strongest band", () => {
  expect(linkLevel("")).toBe("")
  expect(linkLevel("2.4 GHz 0")).toBe("")
  expect(linkLevel("2.4 GHz 1")).toBe("Weak link")
  expect(linkLevel("2.4 GHz 1 · 5 GHz 2")).toBe("Medium link")
  expect(linkLevel("5 GHz 3 · 6 GHz 1")).toBe("Strong link")
})
