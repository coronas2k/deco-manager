import type { UiSnapshot } from "~/bindings/UiSnapshot"

/**
 * Whether the Deco leaves the routing to another router. What that means for each
 * screen: docs/specifications/ui/05-screens.md, "Router or access point". The Rust side
 * decides the same way before a change. An unknown mode hides nothing.
 */
export function isAccessPoint(snap: Pick<UiSnapshot, "mode">): boolean {
  const mode = snap.mode.trim().toLowerCase()
  return mode === "ap" || mode.includes("access")
}

export function modeLabel(snap: Pick<UiSnapshot, "mode">): string {
  return isAccessPoint(snap) ? "Access point" : snap.mode
}
