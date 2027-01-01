import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { sameMac } from "~/lib/clients"

export function unitKey(unit: UiUnit): string {
  return unit.mac || `${unit.nickname}|${unit.ip}`
}

/**
 * The speed of one Deco. Satellites sometimes report 0 while their clients are busy.
 * Then it is the sum of the clients, and `summed` is true.
 */
export function unitRates(snap: UiSnapshot, unit: UiUnit): { down: number | null; up: number | null; summed: boolean } {
  const own = { down: unit.down_kbps, up: unit.up_kbps, summed: false }
  if (unit.main || !unit.online || own.down || own.up || !snap.clients_reported) return own
  const clients = snap.clients.filter((client) => client.online && sameMac(client.unit_mac, unit.mac))
  const total = (rate: (client: UiClient) => number) => clients.reduce((sum, it) => sum + Math.max(rate(it), 0), 0)
  const down = total((client) => client.down_kbps)
  const up = total((client) => client.up_kbps)
  return down || up ? { down, up, summed: true } : own
}
