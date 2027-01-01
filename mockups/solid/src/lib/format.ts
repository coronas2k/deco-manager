import type { Call, Client, Unit } from "~/data"

/** Divides by 1000, as the app does. */
export function rate(kbps: number): string {
  if (!kbps) return "Idle"
  if (kbps < 1000) return `${Math.round(kbps)} kbps`
  return `${kbps >= 9950 ? Math.round(kbps / 1000) : (kbps / 1000).toFixed(1)} Mbps`
}

/** The best band decides, except that "strong" needs all of them. */
export function linkLevel(unit: Unit): string {
  const levels = unit.signal.map(([, level]) => level)
  if (Math.min(...levels) >= 3) return "Strong link"
  return Math.max(...levels) >= 2 ? "Good link" : "Weak link"
}

const two = (n: number) => String(n).padStart(2, "0")
export const clock = (seconds: number) => [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60].map(two).join(":")
export const countdown = (seconds: number) => `${Math.floor(seconds / 60)}:${two(seconds % 60)}`
export const at = (hours: number, minutes: number, seconds = 0) => hours * 3600 + minutes * 60 + seconds

export const byName = (a: Client, b: Client) => a.name.localeCompare(b.name, undefined, { numeric: true })
export const asText = (calls: Call[]) =>
  calls.map((it) => [it.time, `${it.name} ${it.opcode}`.trim(), it.note, it.ok ? "ok" : "error"].join("\t")).join("\n")
