import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiConnectionState } from "~/bindings/UiConnectionState"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { readTime } from "~/lib/format"

export type Tone = "ok" | "warn" | "destructive" | "idle"
/** Why the app stays away from the router. While one applies, nothing else decides what is shown. */
type StayAway = Exclude<UiConnectionState, "">
export type ConnectionState =
  | StayAway
  | "server_gone"
  | "signed-out"
  | "connecting"
  | "failed"
  | "refreshing"
  | "stale"
  | "connected"

export type ConnectionView = {
  state: ConnectionState
  tone: Tone
  word: string
  /** When the data on screen was read. Empty without data. */
  time: string
  hasData: boolean
  /** The data on screen is old: there is no connection or the last read is long ago. */
  outdated: boolean
  /** The Connection item in the navigation gets a dot. */
  attention: Tone | null
}

type Local = {
  refreshing: boolean
  /** A phone app came back to the screen and waits for its connection. */
  returning: boolean
  /** On the web: the server of this page does not answer, so nobody knows the state. */
  serverGone: boolean
  autoRefresh: boolean
  /** When the window was last shown. A refresh gets 5 seconds before old data is called old. */
  shownAtUnix: number
}

const LOOK: Record<ConnectionState, [Tone, string]> = {
  locked: ["destructive", "Sign-in stopped"],
  paused: ["warn", "Paused"],
  waiting: ["warn", "Waiting"],
  unreachable: ["warn", "Not reachable"],
  host_key_changed: ["destructive", "Not trusted"],
  unsupported: ["destructive", "Not supported"],
  server_gone: ["warn", "Server not reachable"],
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
  const hasData = snap.pulled_at_unix !== null && state !== "unsupported"
  const calm = state === "signed-out" || state === "connected" || state === "refreshing" || state === "connecting"
  return {
    state,
    tone,
    word,
    time: hasData && state !== "signed-out" ? readTime(snap.pulled_at_unix, nowUnix) : "",
    hasData,
    outdated: !calm || (state === "connecting" && isOld(snap, local, nowUnix)),
    attention: calm ? null : tone,
  }
}

function connectionState(snap: UiSnapshot, local: Local, nowUnix: number): ConnectionState {
  if (local.serverGone) return "server_gone"
  if (snap.connection.state) return snap.connection.state
  if (snap.status === "connecting" || local.returning) return "connecting"
  if (snap.status === "failed") return "failed"
  if (snap.status !== "connected") return "signed-out"
  if (local.refreshing) return "refreshing"
  return isOld(snap, local, nowUnix) && nowUnix - local.shownAtUnix >= 5 ? "stale" : "connected"
}

function isOld(snap: UiSnapshot, local: Local, nowUnix: number): boolean {
  const limit = local.autoRefresh ? 60 : 300
  return snap.pulled_at_unix !== null && nowUnix - snap.pulled_at_unix > limit
}

export const UNREACHABLE_ADVICE =
  "Connect to your home Wi-Fi and try again. If you are at home, check that Deco may use the local network in the system settings."

/** Minutes and seconds until a time. Never below zero. */
export function countdown(untilUnix: number | null, nowUnix: number): string {
  if (untilUnix === null) return ""
  const seconds = Math.max(0, Math.ceil(untilUnix - nowUnix))
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`
}

/** How long ago something was, as "12 minutes ago". Only for what is at least a minute old. */
export function ago(sinceUnix: number | null, nowUnix: number): string {
  if (sinceUnix === null) return ""
  const minutes = Math.max(1, Math.floor((nowUnix - sinceUnix) / 60))
  const [count, unit] =
    minutes < 60 ? [minutes, "minute"] : minutes < 1440 ? [Math.floor(minutes / 60), "hour"] : [Math.floor(minutes / 1440), "day"]
  return `${count} ${unit}${count === 1 ? "" : "s"} ago`
}

/** A blank password stands for the saved one, which belongs to one address and one account. */
export function isSavedLogin(saved: SavedLoginView | null, host: string, email: string): boolean {
  return saved !== null && saved.host.trim() === host.trim() && saved.email.trim() === email.trim()
}
