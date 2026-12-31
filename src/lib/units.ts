import type { UiFirmwareInfo } from "~/bindings/UiFirmwareInfo"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { sameMac } from "~/lib/clients"
import { unitTitle } from "~/lib/format"

/** The first item of the list. It stands for the whole network. */
export const ALL = "all"

export function unitKey(unit: UiUnit): string {
  return unit.mac || `${unit.nickname}|${unit.ip}`
}

/** "3 units, 1 update" */
export function unitsSummary(snap: UiSnapshot): string {
  if (!snap.units_reported) return "Not reported"
  const updates = snap.units.filter((unit) => unit.need_upgrade).length
  const units = `${snap.units.length} ${snap.units.length === 1 ? "unit" : "units"}`
  return updates === 0 ? units : `${units}, ${updates} ${updates === 1 ? "update" : "updates"}`
}

/** The name of the Deco that this one is connected through. Empty when nobody knows. */
export function connectedThrough(unit: UiUnit, units: UiUnit[]): string {
  if (unit.main) return "Internet"
  const parent = units.find((it) => it !== unit && it.mac !== "" && sameMac(it.mac, unit.parent_mac))
  return parent ? unitTitle(parent.nickname, parent.main) : ""
}

export function updateLabel(it: { need_upgrade: boolean; new_version: string }): string {
  if (!it.need_upgrade) return "Up to date"
  return it.new_version ? `Update ${it.new_version}` : "Update available"
}

export function firmwareName(it: UiFirmwareInfo): string {
  return [it.model || "Deco", it.hardware].filter(Boolean).join(" · ")
}

export function firmwareLabel(it: UiFirmwareInfo): string {
  return `${it.current_version || "—"} · ${updateLabel(it)}`
}

/** Online clients on one Deco. Empty when the router did not report clients. */
export function clientCount(snap: UiSnapshot, unit: UiUnit): string {
  if (!snap.clients_reported) return ""
  return String(snap.clients.filter((client) => client.online && sameMac(client.unit_mac, unit.mac)).length)
}
