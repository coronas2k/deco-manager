import { createEffect, flush, onSettled } from "solid-js"

/**
 * Lets the Back button of a browser do what Back does in the app. The history of the
 * browser gets one entry for each step that `depth` says Back can take.
 */
export function createBrowserBack(depth: () => number, back: () => void): void {
  /** How many entries the app needs, and on which one the browser stands. */
  let wanted = 0
  let at = 0
  /** The browser moves later than it is asked to. An entry added before that would end up in the wrong place. */
  let moving = false
  history.replaceState(0, "")

  const follow = () => {
    if (moving) return
    if (at > wanted) {
      moving = true
      return history.go(wanted - at)
    }
    while (at < wanted) history.pushState(++at, "")
  }
  createEffect(depth, (steps) => {
    wanted = steps
    follow()
  })
  onSettled(() => {
    const onPop = (event: PopStateEvent) => {
      at = typeof event.state === "number" ? event.state : 0
      if (moving) {
        // The app went back by itself. What opened since then gets its entry now.
        moving = false
        return follow()
      }
      // Forward leads nowhere: what was there is closed.
      if (at > wanted) return follow()
      const position = at
      while (wanted > position) {
        wanted--
        back()
        flush()
      }
    }
    window.addEventListener("popstate", onPop)
    return () => window.removeEventListener("popstate", onPop)
  })
}
