import { expect, it } from "vitest"
import { isAccessPoint, modeLabel } from "./mode"

it("knows an access point, and hides nothing when the mode is unknown", () => {
  for (const mode of ["AP", " ap ", "Access Point", "access_point"]) {
    expect(isAccessPoint({ mode }), mode).toBe(true)
    expect(modeLabel({ mode })).toBe("Access point")
  }
  for (const mode of ["Router", "", "map", "FAP"]) {
    expect(isAccessPoint({ mode }), mode).toBe(false)
    expect(modeLabel({ mode })).toBe(mode)
  }
})
