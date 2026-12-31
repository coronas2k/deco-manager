import { createSignal } from "solid-js"
import type { UiFoundDeco } from "~/bindings/UiFoundDeco"
import * as backend from "~/lib/backend"

/** The search for Decos on the local network. It goes on when its list is closed or the screen changes. */
export function createDiscovery() {
  const [state, setState] = createSignal<"idle" | "running" | "done" | "failed">("idle")
  const [found, setFound] = createSignal<UiFoundDeco[]>([])
  const [error, setError] = createSignal("")
  let running = false

  const search = async () => {
    if (running) return
    running = true
    setFound([])
    setState("running")
    try {
      setFound(await backend.discover())
      setState("done")
    } catch (reason) {
      setError(typeof reason === "string" ? reason : "The search did not work.")
      setState("failed")
    } finally {
      running = false
    }
  }
  return {
    state,
    found,
    error,
    search,
    /** Once is enough, however often the list opens. */
    searchOnce: () => {
      if (state() === "idle") void search()
    },
    /** An old result says nothing about the network of today. */
    forget: () => {
      if (!running) setState("idle")
    },
  }
}
