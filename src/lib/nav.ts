export type ScreenId =
  | "overview"
  | "clients"
  | "units"
  | "wifi"
  | "internet"
  | "local-network"
  | "security"
  | "messages"
  | "connection"
  | "about"

export type NavGroup = { label: string; items: { id: ScreenId; label: string }[] }

export const NAV: NavGroup[] = [
  {
    label: "",
    items: [
      { id: "overview", label: "Overview" },
      { id: "clients", label: "Clients" },
      { id: "units", label: "Deco units" },
    ],
  },
  {
    label: "Network",
    items: [
      { id: "wifi", label: "Wi-Fi" },
      { id: "internet", label: "Internet" },
      { id: "local-network", label: "Local network" },
      { id: "security", label: "Security" },
    ],
  },
  {
    label: "App",
    items: [
      { id: "messages", label: "Messages" },
      { id: "connection", label: "Connection" },
      { id: "about", label: "About" },
    ],
  },
]

/** In shortcut order: Ctrl+1 to Ctrl+9, then Ctrl+0. */
export const SCREENS = NAV.flatMap((group) => group.items)

export type Tab = "overview" | "clients" | "more"

/** One screen on the way to where the user is. `item` is the unit or client that was chosen. */
export type Place = { screen: ScreenId | "more"; item?: string }

/** The first place is a phone tab, the last one is on screen. Never empty. */
export type Trail = Place[]

export function placeLabel(place: Place): string {
  if (place.screen === "more") return "More"
  return SCREENS.find((screen) => screen.id === place.screen)?.label ?? ""
}

/** The way to a screen chosen in the navigation. */
export function trailTo(screen: ScreenId): Trail {
  return screen === "overview" || screen === "clients" ? [{ screen }] : [{ screen: "more" }, { screen }]
}

export function currentTab(trail: Trail): Tab {
  const last = trail[trail.length - 1].screen
  return last === "overview" || last === "clients" ? last : "more"
}

/** The "More" list exists on phones only. With a sidebar, Overview takes its place. */
export function visiblePlace(trail: Trail, phone: boolean): Place {
  const last = trail[trail.length - 1]
  return last.screen === "more" && !phone ? { screen: "overview" } : last
}

/** Where Back leads, or null when it should leave the app. */
export function backTrail(trail: Trail, phone: boolean): Trail | null {
  if (visiblePlace(trail, phone).screen === "overview") return null
  return phone && trail.length > 1 ? trail.slice(0, -1) : trailTo("overview")
}

/**
 * The way after an item was chosen in a list that shows its details beside it.
 * The list stays on the way, so that Back finds it if the window becomes a phone layout.
 */
export function withItem(trail: Trail, item: string): Trail {
  const last = trail[trail.length - 1]
  return [...(last.item === undefined ? trail : trail.slice(0, -1)), { ...last, item }]
}
