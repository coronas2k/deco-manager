import { expect, it } from "vitest"
import { backTrail, currentTab, placeLabel, SCREENS, trailTo, type Trail, visiblePlace, withItem } from "./nav"

it("has ten screens in shortcut order", () => {
  expect(SCREENS.map((screen) => screen.label)).toEqual([
    "Overview",
    "Clients",
    "Deco units",
    "Wi-Fi",
    "Internet",
    "Local network",
    "Security",
    "Messages",
    "Connection",
    "About",
  ])
})

it("goes back one step at a time on a phone, then to Overview, then out", () => {
  const steps: string[] = []
  let trail: Trail | null = [...trailTo("units"), { screen: "units", item: "a" }]
  while (trail) {
    steps.push(placeLabel(visiblePlace(trail, true)))
    trail = backTrail(trail, true)
  }
  expect(steps).toEqual(["Deco units", "Deco units", "More", "Overview"])
})

it("goes straight to Overview when there is a sidebar", () => {
  expect(backTrail(trailTo("wifi"), false)).toEqual([{ screen: "overview" }])
  expect(backTrail(trailTo("overview"), false)).toBeNull()
})

it("shows Overview in place of the More list when there is a sidebar", () => {
  expect(visiblePlace([{ screen: "more" }], false)).toEqual({ screen: "overview" })
  expect(visiblePlace([{ screen: "more" }], true)).toEqual({ screen: "more" })
  expect(backTrail([{ screen: "more" }], false)).toBeNull()
})

it("marks the tab of the screen", () => {
  expect(currentTab(trailTo("clients"))).toBe("clients")
  expect(currentTab(trailTo("messages"))).toBe("more")
  expect(currentTab([{ screen: "overview" }, { screen: "clients", item: "a" }])).toBe("clients")
})

it("keeps the list on the way when an item is chosen beside it", () => {
  const first = withItem(trailTo("units"), "a")
  expect(first).toEqual([{ screen: "more" }, { screen: "units" }, { screen: "units", item: "a" }])
  expect(withItem(first, "b")).toEqual([{ screen: "more" }, { screen: "units" }, { screen: "units", item: "b" }])
  expect(withItem([{ screen: "overview" }, { screen: "units", item: "a" }], "b")).toEqual([
    { screen: "overview" },
    { screen: "units", item: "b" },
  ])
})
