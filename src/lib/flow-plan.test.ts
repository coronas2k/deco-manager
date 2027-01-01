import { describe, expect, it } from "vitest"
import { planColumns } from "./flow-plan"

const deco = (key: string, parent: string | null, online = true) => ({ key, parent, online })
const plan = (decos: ReturnType<typeof deco>[], changes = {}) =>
  planColumns({ width: 1384, decos, accessPoint: false, internet: "online", ...changes })
const four = [deco("a", null), deco("b", "a"), deco("c", "a"), deco("d", "c")]

describe("columns", () => {
  it("fill the width to the last pixel", () => {
    const { lead, column, gap } = plan(four)
    expect([lead, gap]).toEqual([136, 36])
    expect(lead + 4 * column + 3 * gap).toBe(1384)
  })
  it("come closer when there is less room", () => {
    expect(plan(four, { width: 804 })).toMatchObject({ lead: 100, gap: 22, tight: true })
    expect(plan(four, { accessPoint: true })).toMatchObject({ lead: 136, gap: 36 })
    expect(plan(four, { accessPoint: true, width: 904 })).toMatchObject({ lead: 86, gap: 22 })
  })
  it("leave out a speed without room", () => {
    expect(plan(four, { width: 804 }).wires[0].label).toBeNull()
    expect(plan(four).wires[0].label).toEqual({ x: 88, y: 68 })
  })
  it("say what each connector carries", () => {
    const kinds = (changes = {}, all = four) => plan(all, changes).wires.map((it) => it.kind)
    expect(kinds({}, [deco("a", null), deco("b", "a", false)])).toEqual(["live", "off"])
    expect(kinds({ internet: "offline" })[0]).toBe("down")
    expect(kinds({ internet: "unreported" })[0]).toBe("plain")
    expect(kinds({ accessPoint: true })).toEqual(["plain", "live", "live", "live", "live"])
  })
  it("give each connector that passes a Deco its own track, the longest on top", () => {
    const star = [deco("a", null), ...["b", "c", "d", "e"].map((key) => deco(key, "a"))]
    const { wires, rise } = plan(star)
    expect(rise).toBe(48)
    expect(wires.slice(2).map((it) => it.label?.y)).toEqual([66, 42, 18])
    expect(wires[1].label?.y).toBe(68 + rise)
  })
  it("do not fail without a Deco", () => {
    expect(plan([])).toMatchObject({ wires: [], rise: 0 })
  })
})
