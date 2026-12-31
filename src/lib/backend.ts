import { invoke } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

export const currentSnapshot = () => invoke<UiSnapshot>("current_snapshot")
export const pull = () => invoke<void>("pull")
export const savedLogin = () => invoke<SavedLoginView | null>("saved_login")

export function onSnapshot(show: (snap: UiSnapshot) => void): Promise<UnlistenFn> {
  return listen<UiSnapshot>("snapshot", (event) => show(event.payload))
}
