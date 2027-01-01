import { describe, expect, it } from "vitest"
import { flowForm, lead, panelOver } from "./columns"

const at = (width: number, decos: number, accessPoint = false) => ({ width, decos, accessPoint, phone: false })

describe("columns or tree", () => {
  it.each([
    [860, 4, false, "columns"],
    [860, 4, true, "tree"],
    [960, 4, false, "columns"],
    [960, 4, true, "columns"],
    [960, 5, false, "tree"],
    [1120, 5, false, "columns"],
    [1120, 4, true, "columns"],
    [1440, 7, false, "columns"],
    [768, 4, false, "tree"],
  ] as const)("%i wide with %i Decos, access point %s: %s", (width, decos, ap, form) => {
    expect(flowForm(at(width, decos, ap))).toBe(form)
  })
  it("is always a tree on a phone, also on its side", () => {
    expect(flowForm({ ...at(844, 2), phone: true })).toBe("tree")
  })
  it("does not divide by zero without a Deco", () => {
    expect(flowForm(at(960, 0))).toBe("columns")
  })
  it("gives Internet more room only when the Decos have enough", () => {
    expect(lead(1384, 4, false)).toBe(136)
    expect(lead(1384, 4, true)).toBe(272)
    expect(lead(1384, 7, false)).toBe(100)
    expect(lead(904, 2, true)).toBe(172)
  })
})

describe("a panel", () => {
  it("lies over the content below 1180px and on phones", () => {
    expect(panelOver({ ...at(1179, 2), network: false })).toBe(true)
    expect(panelOver({ ...at(1180, 2), network: false })).toBe(false)
    expect(panelOver({ ...at(1400, 2), phone: true, network: false })).toBe(true)
  })
  it("lies over the columns when they would not fit beside it", () => {
    expect(panelOver({ ...at(1280, 4), network: true })).toBe(false)
    expect(panelOver({ ...at(1280, 6), network: true })).toBe(true)
    expect(panelOver({ ...at(1280, 6), network: false })).toBe(false)
  })
  it("stands beside a tree", () => {
    expect(panelOver({ ...at(1280, 9), network: true })).toBe(false)
  })
})
