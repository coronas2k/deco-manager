import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { ConnectionView, Tone } from "~/lib/connection"

export function verdict(snap: UiSnapshot, view: ConnectionView): { tone: Tone; text: string } {
  const known = snap.internet === "online" || snap.internet === "offline"
  if (view.outdated && known) {
    return { tone: "idle", text: `Internet was ${snap.internet} at ${view.time}` }
  }
  if (snap.internet === "offline") return { tone: "destructive", text: "Internet is offline" }
  if (snap.internet !== "online") return { tone: "idle", text: "Internet status not reported" }
  const offline = snap.units.filter((unit) => !unit.online).length
  if (offline === 0) return { tone: "ok", text: "Internet is online" }
  const decos = offline === 1 ? "1 Deco is" : `${offline} Decos are`
  return { tone: "warn", text: `Internet is online, ${decos} offline` }
}

export function summary(snap: UiSnapshot): string[] {
  const count = (items: { online: boolean }[]) => `${items.filter((item) => item.online).length}/${items.length} online`
  const updates = snap.units.filter((unit) => unit.need_upgrade).length
  const parts = [
    snap.units_reported ? `Decos ${count(snap.units)}` : "Decos not reported",
    snap.clients_reported ? `Clients ${count(snap.clients)}` : "Clients not reported",
  ]
  if (updates > 0) parts.push(`${updates} ${updates === 1 ? "update" : "updates"} available`)
  return parts
}

/** What the main Deco itself reports. -1 stands for "no rate". */
export function mainRates(snap: UiSnapshot): { down: number; up: number } {
  const main = snap.units.find((unit) => unit.main)
  return { down: main?.down_kbps ?? -1, up: main?.up_kbps ?? -1 }
}

export function clientKey(client: UiClient): string {
  return client.mac || `${client.name}|${client.ip}`
}

/**
 * Keys of the online clients, busiest first. While the same clients are online
 * the previous order stays, so that rows do not jump on every refresh.
 */
export function busiestFirst(clients: UiClient[], previous: string[] = []): string[] {
  const online = clients.filter((client) => client.online)
  const keys = new Set(online.map(clientKey))
  if (keys.size === previous.length && previous.every((key) => keys.has(key))) return previous
  const traffic = (client: UiClient) => Math.max(client.down_kbps, 0) + Math.max(client.up_kbps, 0)
  online.sort((a, b) => traffic(b) - traffic(a) || a.name.localeCompare(b.name))
  return [...new Set(online.map(clientKey))]
}
