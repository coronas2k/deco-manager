import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { readTime } from "~/lib/format"

export type Tone = "ok" | "warn" | "destructive" | "idle"
export type ConnectionState = "signed-out" | "connecting" | "failed" | "refreshing" | "stale" | "connected"

export type ConnectionView = {
  state: ConnectionState
  tone: Tone
  word: string
  /** When the data on screen was read. Empty without data. */
  time: string
  hasData: boolean
  /** The data on screen is old: the connection was lost or the last read is long ago. */
  outdated: boolean
  /** The Connection item in the navigation gets a dot. */
  attention: Tone | null
}

type Local = {
  refreshing: boolean
  autoRefresh: boolean
  /** When the window was last shown. A refresh gets 5 seconds before old data is called old. */
  shownAtUnix: number
}

const LOOK: Record<ConnectionState, [Tone, string]> = {
  "signed-out": ["idle", "Signed out"],
  connecting: ["idle", "Connecting"],
  failed: ["destructive", "Connection failed"],
  refreshing: ["ok", "Refreshing"],
  stale: ["warn", "Out of date"],
  connected: ["ok", "Connected"],
}

export function connectionView(snap: UiSnapshot, local: Local, nowUnix: number): ConnectionView {
  const state = connectionState(snap, local, nowUnix)
  const [tone, word] = LOOK[state]
  const hasData = snap.pulled_at_unix !== null
  const outdated = state === "failed" || state === "stale"
  return {
    state,
    tone,
    word,
    time: state === "signed-out" ? "" : readTime(snap.pulled_at_unix, nowUnix),
    hasData,
    outdated,
    attention: outdated ? tone : null,
  }
}

function connectionState(snap: UiSnapshot, local: Local, nowUnix: number): ConnectionState {
  if (snap.status === "connecting") return "connecting"
  if (snap.status === "failed") return "failed"
  if (snap.status !== "connected") return "signed-out"
  if (local.refreshing) return "refreshing"
  const limit = local.autoRefresh ? 60 : 300
  const old = snap.pulled_at_unix !== null && nowUnix - snap.pulled_at_unix > limit
  return old && nowUnix - local.shownAtUnix >= 5 ? "stale" : "connected"
}
