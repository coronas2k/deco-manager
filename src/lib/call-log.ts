import type { UiLogLine } from "~/bindings/UiLogLine"

export function callSummary(log: UiLogLine[]): string {
  const failed = log.filter((line) => !line.ok).length
  if (failed > 0) return `${log.length - failed} ok · ${failed} failed`
  if (log.length === 0) return "No calls yet"
  return log.length === 1 ? "1 call" : `${log.length} calls`
}

/** One call per line, its four values with tabs between them. */
export const logText = (log: UiLogLine[]) =>
  log.map(({ when, endpoint, note, ok }) => [when, endpoint, note, ok ? "ok" : "error"].join("\t")).join("\n")
