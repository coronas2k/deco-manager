import { createSignal, flush } from "solid-js"
import type { SectionId } from "~/lib/settings-rows"

/** Where the user is on the page Settings. `show` opens the page. */
export function createSettingsPage(show: () => void) {
  /** The section that the list at the left marks. */
  const [section, setSection] = createSignal<SectionId | null>(null)
  /** Opens Settings at a section, or at one of its rows. */
  const goTo = (id: SectionId, rowId?: string) => {
    show()
    setSection(id)
    flush()
    const heading = document.querySelector<HTMLElement>(`#${id} h2`)
    const row = rowId === undefined ? null : document.querySelector(`[data-row="${CSS.escape(rowId)}"]`)
    row ? row.scrollIntoView({ block: "center" }) : heading?.scrollIntoView({ block: "start" })
    heading?.focus({ preventScroll: true })
  }
  return { section, setSection, goTo }
}
