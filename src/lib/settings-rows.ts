import type { Setting } from "~/bindings/Setting"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

/** The element ids of the sections on the page. `router` exists only for an access point. */
export type SectionId = "wifi" | "internet" | "local" | "security" | "decos" | "router" | "this-app" | "log"
export type ListId = "leases" | "reservations" | "ports" | "routes" | "profiles" | "access" | "blocked"

export type Row = {
  /** Unique on the page. */
  id: string
  label: string
  /** What stands at the right. Never empty: a missing value is "Not reported". */
  value: string
  caption?: string
  /** What the copy button copies. */
  copy?: string
  /** Has a switch. */
  setting?: Setting
  /** Opens the page of this list. Left out when there are no entries. */
  list?: ListId
}
export type Section = { id: SectionId; title: string; rows: Row[] }
export type ListPage = { title: string; count: string; columns: string[]; rows: string[][] }

/** The sections with values from the Deco, in the order of the page. */
export function settingSections(_snap: UiSnapshot): Section[] {
  return []
}

export function listPage(id: ListId, _snap: UiSnapshot): ListPage {
  return { title: id, count: "", columns: [], rows: [] }
}
