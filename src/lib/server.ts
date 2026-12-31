// The way to the server that shows this page (`crates/deco-server`). The apps do not use it.
import type { UiSnapshot } from "~/bindings/UiSnapshot"

const RETRY_AFTER_MS = 3000
const NOT_REACHABLE = "The server does not answer."

/** One command. Fails with a sentence for the user, as in the apps. */
export async function post<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  let response: Response
  let answer: unknown
  try {
    response = await fetch(`/api/${command}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(args),
    })
    answer = await response.json()
  } catch {
    // No answer, or one from something in between.
    throw NOT_REACHABLE
  }
  if (response.ok) return answer as T
  throw answer
}

/**
 * Receives snapshots while this page is visible. The server counts the open streams:
 * without one, it ends the router session after a while. It also ends each stream from
 * time to time, to notice pages that are gone. None of this causes a password attempt.
 */
export function receiveSnapshots(show: (snap: UiSnapshot) => void, reachable: (is: boolean) => void): () => void {
  let source: EventSource | undefined
  let timer: ReturnType<typeof setTimeout> | undefined
  const close = () => {
    clearTimeout(timer)
    source?.close()
    source = undefined
  }
  const open = () => {
    close()
    const current = new EventSource("/api/snapshots")
    const openedAt = Date.now()
    let received = false
    source = current
    current.onmessage = (event: MessageEvent<string>) => {
      received = true
      reachable(true)
      show(JSON.parse(event.data) as UiSnapshot)
    }
    current.onerror = async () => {
      // The browser would try again by itself, but does not say why it failed.
      current.close()
      if (!received) {
        const answers = await post<UiSnapshot>("current_snapshot").then(
          (snap) => {
            if (source === current) show(snap)
            return true
          },
          () => false,
        )
        if (source !== current) return
        reachable(answers)
      }
      const wait = Math.max(0, RETRY_AFTER_MS - (Date.now() - openedAt))
      timer = setTimeout(open, received ? wait : RETRY_AFTER_MS)
    }
  }
  const onVisibility = () => (document.visibilityState === "visible" ? open() : close())
  document.addEventListener("visibilitychange", onVisibility)
  onVisibility()
  return () => {
    document.removeEventListener("visibilitychange", onVisibility)
    close()
  }
}
