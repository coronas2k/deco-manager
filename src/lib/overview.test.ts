import { expect, it } from "vitest"
import type { UiUnit } from "~/bindings/UiUnit"
import { emptySnapshot } from "./empty-snapshot"
import { mainRates } from "./overview"

const unit = (changes: Partial<UiUnit>) => ({ online: true, main: false, ...changes }) as UiUnit

it("takes the rates of the main Deco only", () => {
  const rates = (units: UiUnit[]) => mainRates({ ...emptySnapshot(), units })
  expect(rates([unit({ down_kbps: 1, up_kbps: 1 }), unit({ main: true, down_kbps: 28, up_kbps: 4 })])).toEqual({
    down: 28,
    up: 4,
  })
  expect(rates([unit({ down_kbps: 1, up_kbps: 1 })])).toEqual({ down: -1, up: -1 })
})
