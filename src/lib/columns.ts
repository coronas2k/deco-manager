/** The side padding of a page, both sides together. */
export const PAGE_PADDING = 56
export const PANEL_WIDTH = 320
/** From here a panel stands beside the content. */
const BESIDE_FROM = 1180
/** A Deco needs at least this much, with the gap to the next one. */
const PITCH_MIN = 175

/** Space for Internet, and for the router of an access point. They take less when the Decos need it. */
export function lead(content: number, decos: number, accessPoint: boolean): number {
  const roomy = accessPoint ? 272 : 136
  if (content >= 1000 && (content - roomy) / decos >= 210) return roomy
  return accessPoint ? 172 : 100
}

const fits = (content: number, decos: number, accessPoint: boolean) =>
  (content - lead(content, decos, accessPoint)) / Math.max(decos, 1) >= PITCH_MIN

export type Form = "columns" | "tree"

/** How Network shows the flow. An open panel never changes it. */
export function flowForm(now: { width: number; phone: boolean; decos: number; accessPoint: boolean }): Form {
  return !now.phone && fits(now.width - PAGE_PADDING, now.decos, now.accessPoint) ? "columns" : "tree"
}

/** Whether a panel lies over the content. Beside columns it takes its room only if they still fit. */
export function panelOver(now: { width: number; phone: boolean; decos: number; accessPoint: boolean; network: boolean }): boolean {
  if (now.phone || now.width < BESIDE_FROM) return true
  if (!now.network || flowForm(now) === "tree") return false
  return !fits(now.width - PAGE_PADDING - PANEL_WIDTH, now.decos, now.accessPoint)
}
