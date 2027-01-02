import { describe, expect, it } from "vitest"
import { placeLabel, sameMac, spotLabel, spotOf, withPriority } from "./changes"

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
