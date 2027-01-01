import { createEffect, For, onSettled } from "solid-js"
import { Button } from "~/components/ui/button"
import type { SectionId } from "~/lib/settings-rows"
import { useDeco } from "~/state"

/** The sections of Settings. The mark follows the scrolling. On phones there is none: the list scrolls away. C-27. */
export function SectionList(props: { sections: { id: SectionId; title: string }[] }) {
  const deco = useDeco()
  let list!: HTMLElement
  onSettled(() => {
    const content = document.getElementById("content")!
    const { follow } = deco.settingsPage
    follow()
    content.addEventListener("scroll", follow, { passive: true })
    return () => content.removeEventListener("scroll", follow)
  })
  // In a low window the list scrolls by itself. The mark stays in view.
  createEffect(deco.settingsPage.section, () => {
    const mark = list.querySelector<HTMLElement>("[aria-current]")
    if (!mark || deco.phone()) return
    if (mark.offsetTop < list.scrollTop) list.scrollTop = mark.offsetTop
    else list.scrollTop = Math.max(list.scrollTop, mark.offsetTop + mark.offsetHeight - list.clientHeight)
  })
  return (
    <nav ref={list} class="section-list" aria-label="Sections">
      <For each={props.sections} keyed={(it) => it.id}>
        {(it) => (
          <Button
            variant="item"
            aria-current={!deco.phone() && deco.settingsPage.section() === it().id ? "true" : undefined}
            class="phone:min-h-9 phone:hit phone:border-border phone:px-3 tablet:min-h-12"
            onClick={() => deco.settingsPage.goTo(it().id)}
          >
            {it().title}
          </Button>
        )}
      </For>
    </nav>
  )
}
