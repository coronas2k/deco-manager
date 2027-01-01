import { createSignal, flush } from "solid-js"
import type { SectionId } from "~/lib/settings-rows"

/** A section counts as reached when its heading is this far below the upper edge of the content. */
const REACHED_PX = 106

/** Where the user is on the page Settings. `show` opens the page. */
export function createSettingsPage(show: () => void) {
  /** The section that the list at the left marks. */
  const [section, setSection] = createSignal<SectionId | null>(null)
  const content = () => document.getElementById("content")!
  /** Where the last press scrolled to. A section near the end cannot get to the top, and stays marked. */
  let held: number | undefined

  /** Opens Settings at a section, or at one of its rows. */
  const goTo = (id: SectionId, rowId?: string) => {
    show()
    setSection(id)
    flush()
    const row = rowId === undefined ? null : document.querySelector(`[data-row="${CSS.escape(rowId)}"]`)
    if (row) row.scrollIntoView({ block: "center" })
    else document.getElementById(id)?.scrollIntoView({ block: "start" })
    held = content().scrollTop
    document.querySelector<HTMLElement>(`#${id} h2`)?.focus({ preventScroll: true })
  }
  /** Marks the section that the user has scrolled to. At the end of the page it is the last one. */
  const follow = () => {
    const box = content()
    if (box.scrollTop === held) return
    held = undefined
    const all = [...box.querySelectorAll<HTMLElement>("section[id]")]
    const top = box.getBoundingClientRect().top + REACHED_PX
    const end = box.scrollTop > 0 && box.scrollTop + box.clientHeight >= box.scrollHeight - 2
    const reached = end ? all.at(-1) : (all.findLast((it) => it.getBoundingClientRect().top < top) ?? all[0])
    if (reached) setSection(reached.id as SectionId)
  }
  return { section, goTo, follow }
}
