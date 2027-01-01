import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

/** What the main Deco itself reports. -1 stands for "no rate". */
export function mainRates(snap: UiSnapshot): { down: number; up: number } {
  const main = snap.units.find((unit) => unit.main)
  return { down: main?.down_kbps ?? -1, up: main?.up_kbps ?? -1 }
}

export function clientKey(client: UiClient): string {
  return client.mac || `${client.name}|${client.ip}`
}
