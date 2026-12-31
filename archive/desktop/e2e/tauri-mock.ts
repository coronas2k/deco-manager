import type { Page } from "@playwright/test"
import type { SavedLogin } from "../../src/lib/mesh"
import type { FoundUnit, UiSnapshot } from "../../src/lib/types"

export interface TauriMockOptions {
  initialSnapshot: UiSnapshot
  savedLogin?: SavedLogin | null
  discoveredUnits?: FoundUnit[]
  connectSnapshot?: UiSnapshot
  pullSnapshot?: UiSnapshot
}

export interface RecordedCall {
  cmd: string
  args?: unknown
}

declare global {
  interface Window {
    __DECO_E2E_CALLS__?: RecordedCall[]
    __DECO_E2E_EMIT_SNAPSHOT__?: (snap: UiSnapshot) => void
  }
}

export async function installTauriMock(
  page: Page,
  options: TauriMockOptions,
): Promise<void> {
  await page.addInitScript((init: TauriMockOptions) => {
    let currentSnap: UiSnapshot = init.initialSnapshot
    let currentLogin: SavedLogin | null = init.savedLogin ?? null
    const discovered: FoundUnit[] = init.discoveredUnits ?? []
    const calls: RecordedCall[] = []
    const callbacks = new Map<number, (payload: unknown) => void>()
    const snapshotListeners = new Map<number, number>()
    let nextId = 1

    const emitSnapshot = (snap: UiSnapshot) => {
      currentSnap = snap
      for (const handlerId of snapshotListeners.values()) {
        const fn = callbacks.get(handlerId)
        if (fn) {
          fn({ event: "snapshot", id: handlerId, payload: snap })
        }
      }
    }

    window.__DECO_E2E_CALLS__ = calls
    window.__DECO_E2E_EMIT_SNAPSHOT__ = emitSnapshot

    ;(window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
      transformCallback(fn: (payload: unknown) => void) {
        const id = nextId++
        callbacks.set(id, fn)
        return id
      },
      unregisterCallback(id: number) {
        callbacks.delete(id)
      },
      async invoke(cmd: string, args?: Record<string, unknown>) {
        if (cmd === "plugin:event|listen") {
          const eventId = nextId++
          const eventName = args?.event
          const handler = args?.handler
          if (eventName === "snapshot" && typeof handler === "number") {
            snapshotListeners.set(eventId, handler)
          }
          return eventId
        }
        if (cmd === "plugin:event|unlisten") {
          const eventId = args?.eventId
          if (typeof eventId === "number") {
            snapshotListeners.delete(eventId)
          }
          return null
        }
        if (cmd.startsWith("plugin:window|")) {
          return null
        }

        calls.push({ cmd, args })

        switch (cmd) {
          case "current_snapshot":
            return currentSnap
          case "saved_login":
            return currentLogin
          case "discover":
            return discovered
          case "pull":
            if (init.pullSnapshot) {
              setTimeout(() => emitSnapshot(init.pullSnapshot!), 10)
            }
            return null
          case "connect": {
            const host = String(args?.host ?? "").trim()
            const email = String(args?.email ?? "").trim()
            if (!host || !email) {
              throw new Error("Enter the Deco address and account email.")
            }
            currentLogin = { host, email }
            if (init.connectSnapshot) {
              setTimeout(() => emitSnapshot(init.connectSnapshot!), 10)
            }
            return null
          }
          case "disconnect":
            return null
          case "forget_login":
            currentLogin = null
            return null
          case "set_client_filter":
            return null
          default:
            return null
        }
      },
      metadata: {
        currentWindow: { label: "main" },
        currentWebview: { label: "main" },
      },
    }

    ;(
      window as unknown as Record<string, unknown>
    ).__TAURI_EVENT_PLUGIN_INTERNALS__ = {
      unregisterListener(_event: string, eventId: number) {
        snapshotListeners.delete(eventId)
      },
    }
  }, options)
}

export async function getRecordedCalls(page: Page): Promise<RecordedCall[]> {
  return page.evaluate(() => window.__DECO_E2E_CALLS__ ?? [])
}
