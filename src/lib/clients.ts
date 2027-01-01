import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"

export const clientName = (client: { name: string }) => client.name || "Unknown device"
/** The router writes the address of the same Deco in different ways. */
export const sameMac = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase()

/** The Deco with this address. A client without one belongs to no Deco. */
export function unitOf(snap: UiSnapshot, mac: string): UiUnit | undefined {
  return mac.trim() ? snap.units.find((unit) => sameMac(unit.mac, mac)) : undefined
}
