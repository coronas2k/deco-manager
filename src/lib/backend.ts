import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import type { ChangeRequest } from "~/bindings/ChangeRequest"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { Setting } from "~/bindings/Setting"
import type { SettingsState } from "~/bindings/SettingsState"
import type { UiFoundDeco } from "~/bindings/UiFoundDeco"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { onWeb } from "~/lib/platform"
import { post, receiveSnapshots } from "~/lib/server"

/** The same commands with the same answers, in the apps and in a browser. */
const call: <T>(command: string, args?: Record<string, unknown>) => Promise<T> = onWeb ? post : invoke

export const currentSnapshot = () => call<UiSnapshot>("current_snapshot")
/** `byUser`: Refresh was pressed. Then the client list is read sooner than its two minutes. */
export const pull = (byUser: boolean) => call<void>("pull", { byUser })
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

/** The settings with a switch and the last change. Asks the Deco nothing. */
export const settingState = () => call<SettingsState>("setting_state")
/** `seen` is the answer on the screen. Fails when nothing was sent; the result is in `settingState`. */
export const changeSetting = (setting: Setting, on: boolean, seen: string) =>
  call<void>("change_setting", { setting, on, seen })
/** Every change that is no switch. Like `changeSetting`. */
export const applyChange = (request: ChangeRequest) => call<void>(onWeb ? "change" : "apply_change", { request })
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
