import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import type { LightState } from "~/bindings/LightState"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiFoundDeco } from "~/bindings/UiFoundDeco"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { onWeb } from "~/lib/platform"
import { post, receiveSnapshots } from "~/lib/server"

/** The same commands with the same answers, in the apps and in a browser. */
const call: <T>(command: string, args?: Record<string, unknown>) => Promise<T> = onWeb ? post : invoke

export const currentSnapshot = () => call<UiSnapshot>("current_snapshot")
export const pull = () => call<void>("pull")
export const savedLogin = () => call<SavedLoginView | null>("saved_login")
export const forgetLogin = () => call<void>("forget_login")

/** Resolves when the attempt has begun. Without a password it uses the saved login. */
export const connect = (host: string, email: string, password: string | null) =>
  call<void>("connect", { host, email, password })
export const disconnect = () => call<void>("disconnect")
export const discover = () => call<UiFoundDeco[]>("discover")
/** `background`: a phone app left the screen. Otherwise the user hands the session to the TP-Link app. */
export const pauseSession = (background: boolean) => call<void>("pause_session", { background })
export const resumeSession = () => call<void>("resume_session")
export const trustHostKey = (fingerprint: string) => call<void>("trust_host_key", { fingerprint })

// The rest is for the trial build only.
export const lightState = () => call<LightState>("light_state")
/** The switch for changes. It is off at every start. */
export const allowChanges = (allowed: boolean) => call<void>("allow_changes", { allowed })
/** `seen` is the answer on the screen. Fails when nothing was sent; the result is in `lightState`. */
export const setNightMode = (on: boolean, seen: string) => call<void>("set_night_mode", { on, seen })
/** The user has looked at the unclear change with this time. */
export const clearChange = (sinceMs: number) => call<void>("clear_change", { sinceMs })

/** `reachable` is only for the web: whether the server of this page answers. */
export async function onSnapshot(
  show: (snap: UiSnapshot) => void,
  reachable: (is: boolean) => void,
): Promise<() => void> {
  if (onWeb) return receiveSnapshots(show, reachable)
  return listen<UiSnapshot>("snapshot", (event) => show(event.payload))
}
