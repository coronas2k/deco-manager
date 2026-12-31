import { invoke } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiFoundDeco } from "~/bindings/UiFoundDeco"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

export const currentSnapshot = () => invoke<UiSnapshot>("current_snapshot")
export const pull = () => invoke<void>("pull")
export const savedLogin = () => invoke<SavedLoginView | null>("saved_login")
export const forgetLogin = () => invoke<void>("forget_login")

/** Resolves when the attempt has begun. Without a password it uses the saved login. */
export const connect = (host: string, email: string, password: string | null) =>
  invoke<void>("connect", { host, email, password })
export const disconnect = () => invoke<void>("disconnect")
export const discover = () => invoke<UiFoundDeco[]>("discover")
/** `background`: a phone app left the screen. Otherwise the user hands the session to the TP-Link app. */
export const pauseSession = (background: boolean) => invoke<void>("pause_session", { background })
export const resumeSession = () => invoke<void>("resume_session")
export const trustHostKey = (fingerprint: string) => invoke<void>("trust_host_key", { fingerprint })

export function onSnapshot(show: (snap: UiSnapshot) => void): Promise<UnlistenFn> {
  return listen<UiSnapshot>("snapshot", (event) => show(event.payload))
}
