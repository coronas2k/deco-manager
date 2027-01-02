import { describe, expect, it } from "vitest"
import { bandChoices, bandsLabel, inMbps, placeLabel, sameMac, spotLabel, spotOf, typedKbps, withPriority } from "./changes"

describe("the place of a change", () => {
  it("is the switch, the device or the list", () => {
    expect(spotOf({ kind: "upnp", target: "" })).toBe("upnp")
    expect(spotOf({ kind: "client_name", target: "02-00" })).toBe("client_name:02-00")
    expect(spotOf({ kind: "reservation_edit", target: "" })).toBe("reservations")
    expect(spotOf({ kind: "route_add", target: "" })).toBe("routes")
  })

  it("has a name, also for a change of a newer version", () => {
    expect(spotLabel("upnp")).toBe("UPnP")
    expect(spotLabel("client_name:02-00")).toBe("Name of a device")
    expect(spotLabel("routes")).toBe("Static routes")
    expect(spotLabel("")).toBe("A change")
  })
})

it("knows a MAC address in every form, and no empty one", () => {
  expect(sameMac("02-00-5e-20-00-01", "02:00:5E:20:00:01")).toBe(true)
  expect(sameMac("02-00-5e-20-00-01", "02-00-5e-20-00-02")).toBe(false)
  expect(sameMac("", "")).toBe(false)
})

it("keeps the name of a place that it does not know", () => {
  expect(placeLabel("living_room")).toBe("Living room")
  expect(placeLabel("garden")).toBe("garden")
})

it("gives an entry the priority of another one, which gets its own", () => {
  const modes = ["1", "2", "3"].map((priority, id) => ({ id, priority }))
  expect(withPriority(modes, 0, "3").map((it) => it.priority)).toEqual(["3", "2", "1"])
  expect(withPriority(modes, 1, "2")).toEqual(modes)
})

it("offers every choice of two bands or more, and one choice for two bands", () => {
  const labels = (bands: string[]) => bandChoices(bands).map(bandsLabel)
  expect(labels(["band2_4", "band5", "band6"]).sort()).toEqual(
    ["2.4 GHz + 5 GHz", "2.4 GHz + 5 GHz + 6 GHz", "2.4 GHz + 6 GHz", "5 GHz + 6 GHz"].sort(),
  )
  expect(labels(["band5", "band7"])).toEqual(["5 GHz + band7"])
  expect(bandChoices([])).toEqual([])
})

it("makes Kbps of what somebody types, and 0 of what is no number", () => {
  expect(typedKbps(" 2,5 ", 1000)).toBe(2500)
  expect(typedKbps("100", 1024)).toBe(102400)
  for (const text of ["", "  ", "fast", "-3", "1.2.3", "Infinity"]) expect(typedKbps(text, 1000)).toBe(0)
  expect(typedKbps("1e99", 1024)).toBe(2 ** 30)
  expect(inMbps(102400, 1024)).toBe("100")
  expect(inMbps(2500, 1000)).toBe("2.5")
  expect(inMbps(-1, 1000)).toBe("")
})
