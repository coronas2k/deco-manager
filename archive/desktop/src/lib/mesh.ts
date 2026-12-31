import { invoke } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import type { FoundUnit, UiSnapshot } from "@/lib/types"

export type SavedLogin = {
  host: string
  email: string
}

export function connect(
  host: string,
  email: string,
  accountPassword: string,
): Promise<void> {
  return invoke<void>("connect", { host, email, accountPassword })
}

export function savedLogin(): Promise<SavedLogin | null> {
  return invoke<SavedLogin | null>("saved_login")
}

export function currentSnapshot(): Promise<UiSnapshot> {
  return invoke<UiSnapshot>("current_snapshot")
}

export function forgetLogin(): Promise<void> {
  return invoke<void>("forget_login")
}

export function disconnect(): Promise<void> {
  return invoke<void>("disconnect")
}

export function pull(): Promise<void> {
  return invoke<void>("pull")
}

export function discover(): Promise<FoundUnit[]> {
  return invoke<FoundUnit[]>("discover")
}

export function setClientFilter(mac: string): Promise<void> {
  return invoke<void>("set_client_filter", { mac })
}

export function listenSnapshot(
  cb: (snap: UiSnapshot) => void,
): Promise<UnlistenFn> {
  return listen<UiSnapshot>("snapshot", (event) => cb(event.payload))
}