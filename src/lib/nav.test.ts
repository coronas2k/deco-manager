import { expect, it } from "vitest"
import { backTrail, currentTab, placeLabel, SCREENS, trailTo, trailToItem, type Trail, visiblePlace } from "./nav"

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

it("keeps one chosen item, so that a narrow window shows it with a way back", () => {
  const chosen = trailToItem(trailTo("clients"), "a")
  expect(chosen).toEqual([{ screen: "clients" }, { screen: "clients", item: "a" }])
  expect(trailToItem(chosen, "b")).toEqual([{ screen: "clients" }, { screen: "clients", item: "b" }])
  expect(trailToItem([{ screen: "overview" }, { screen: "clients", item: "a" }], "b")).toEqual([
    { screen: "overview" },
    { screen: "clients", item: "b" },
  ])
})
