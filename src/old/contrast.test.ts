import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"

// Checks the pairs that docs/specifications/ui/02-foundations.md measured against the colours in use.
const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8")
const css = read("./index.css")
const spec = read("../../docs/specifications/ui/02-foundations.md")

function colours(selector: string): Map<string, string> {
  const block = css.split(`${selector} {`)[1].split("}")[0]
  return new Map([...block.matchAll(/(--[\w-]+): (#[0-9a-f]{6});/g)].map((match) => [match[1], match[2]]))
}
const light = colours("\n:root")
const dark = new Map([...light, ...colours("\n.dark")])

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((at) => {
    const value = Number.parseInt(hex.slice(at, at + 2), 16) / 255
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

function contrast(a: string, b: string): number {
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (high + 0.05) / (low + 0.05)
}

const pairs = [...spec.matchAll(/^\| `(--[\w-]+)` \| `(--[\w-]+)` \| ([\d.]+) \| ([\d.]+) \| ([\d.]+) \|$/gm)]

it("finds the measured pairs", () => expect(pairs.length).toBeGreaterThan(50))

describe.each([
  ["light", light, 3],
  ["dark", dark, 4],
] as const)("%s", (_, palette, column) => {
  it.each(pairs.map((pair) => [pair[1], pair[2], Number(pair[column]), Number(pair[5])] as const))(
    "%s on %s",
    (text, surface, measured, needed) => {
      const actual = contrast(palette.get(text)!, palette.get(surface)!)
      expect(actual).toBeGreaterThanOrEqual(needed)
      expect(actual).toBeCloseTo(measured, 1)
    },
  )
})
