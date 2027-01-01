import type { UiLogLine } from "~/bindings/UiLogLine"
import { readTime } from "~/lib/format"

export function callSummary(log: UiLogLine[]): string {
  const failed = log.filter((line) => !line.ok).length
  if (failed > 0) return `${log.length - failed} ok · ${failed} failed`
  if (log.length === 0) return "No calls yet"
  return log.length === 1 ? "1 call" : `${log.length} calls`
}

/** The time arrives as Unix seconds. The recorded replies hold a clock time already. */
export const callTime = (when: string, nowUnix = Date.now() / 1000) =>
  /^\d+$/.test(when) ? readTime(Number(when), nowUnix) : when

/** One call per line, its four values with tabs between them. */
export const logText = (log: UiLogLine[]) =>
  log.map(({ when, endpoint, note, ok }) => [callTime(when), endpoint, note, ok ? "ok" : "error"].join("\t")).join("\n")

/** "1 call", "4 calls" or "3 ok, 1 failed" */
export function callCount(log: UiLogLine[]): string {
  const failed = log.filter((line) => !line.ok).length
  if (failed > 0) return `${log.length - failed} ok, ${failed} failed`
  return log.length === 1 ? "1 call" : `${log.length} calls`
}

/** "client_list 0x4012": the name and the number of a call. */
export function callName(endpoint: string): { name: string; opcode: string } {
  const [, name, opcode] = /^(.*\S)\s+(0x[\da-f]+)$/i.exec(endpoint) ?? [undefined, endpoint, ""]
  return { name, opcode }
}

/** How many calls stand before those of the last time. Both lists are newest first, and the oldest calls drop out. */
export function newCalls(before: UiLogLine[], now: UiLogLine[]): number {
  const same = (a: UiLogLine, b: UiLogLine) =>
    a.when === b.when && a.endpoint === b.endpoint && a.note === b.note && a.ok === b.ok
  const added = now.findIndex((_, from) => now.slice(from).every((line, i) => i < before.length && same(line, before[i])))
  return added < 0 ? now.length : added
}
