import { createSignal, onSettled } from "solid-js"

const TEXT_FIELD = "input:not([type=radio]), textarea"
/** No keyboard is lower than this, and no browser bar is higher. */
const KEYBOARD_MIN = 120

/**
 * True while the on-screen keyboard is open. No system reports that, but it
 * takes height away while someone writes. The app then uses the height that is left.
 */
export function createKeyboardWatch() {
  const [open, setOpen] = createSignal(false)
  onSettled(() => {
    const view = window.visualViewport
    if (!view) return
    /** The greatest height seen for each width: the one without a keyboard. */
    const full = new Map<number, number>()
    let frame = 0
    const check = () => {
      const height = Math.round(view.height * view.scale)
      const before = full.get(innerWidth) ?? Math.max(height, innerHeight)
      full.set(innerWidth, Math.max(before, height))
      const writing = document.activeElement?.matches(TEXT_FIELD) ?? false
      const isOpen = matchMedia("(pointer: coarse)").matches && writing && before - height > KEYBOARD_MIN
      cancelAnimationFrame(frame)
      if (isOpen) {
        document.documentElement.style.setProperty("--app-height", `${height}px`)
        setOpen(true)
        frame = requestAnimationFrame(() => {
          // iOS moves the whole page up. The app has just made the room itself.
          window.scrollTo(0, 0)
          document.activeElement?.closest("[data-field]")?.scrollIntoView({ block: "nearest" })
        })
      } else {
        // After the media queries, so that the layout does not change twice.
        frame = requestAnimationFrame(() => {
          document.documentElement.style.removeProperty("--app-height")
          setOpen(false)
        })
      }
    }
    check()
    view.addEventListener("resize", check)
    document.addEventListener("focusin", check)
    document.addEventListener("focusout", check)
    return () => {
      cancelAnimationFrame(frame)
      view.removeEventListener("resize", check)
      document.removeEventListener("focusin", check)
      document.removeEventListener("focusout", check)
    }
  })
  return open
}
