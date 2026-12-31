import { createEffect, flush, onSettled } from "solid-js"

/**
 * Lets the Back button of a browser do what Back does in the app. The history of the
 * browser gets one entry for each step that `depth` says Back can take.
 */
export function createBrowserBack(depth: () => number, back: () => void): void {
  let entries = 0
  let ours = 0
  history.replaceState(0, "")
  createEffect(depth, (steps) => {
    if (steps < entries) {
      // The app went back by itself. The entries go, and nothing else happens.
      ours++
      history.go(steps - entries)
    }
    while (entries < steps) history.pushState(++entries, "")
    entries = steps
  })
  onSettled(() => {
    const onPop = (event: PopStateEvent) => {
      if (ours > 0) return void ours--
      const position = typeof event.state === "number" ? event.state : 0
      if (position > entries) {
        // Forward leads nowhere: what was there is closed.
        ours++
        return history.go(entries - position)
      }
      while (entries > position) {
        entries--
        back()
        flush()
      }
    }
    window.addEventListener("popstate", onPop)
    return () => window.removeEventListener("popstate", onPop)
  })
}
