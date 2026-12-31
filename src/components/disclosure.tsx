import type { JSX } from "@solidjs/web"
import { createUniqueId, Show } from "solid-js"
import { IconChevronDown, IconChevronRight } from "~/components/icons"

/** A heading that opens and closes what is below it. The owner remembers which. */
export function Disclosure(props: {
  title: string
  /** Stands after the title, such as a count. */
  note: string
  open: boolean
  onToggle: () => void
  class?: string
  children: JSX.Element
}) {
  const id = createUniqueId()
  return (
    <section class="min-w-0">
      <h2>
        <button
          type="button"
          aria-expanded={props.open ? "true" : "false"}
          aria-controls={id}
          onClick={() => props.onToggle()}
          class={[
            "flex h-9 w-full items-center gap-2 rounded-md text-left text-[0.8125rem]/5 hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent pointer-coarse:h-12",
            props.class,
          ]}
        >
          <Show when={props.open} fallback={<IconChevronRight size={16} class="text-muted-foreground" />}>
            <IconChevronDown size={16} class="text-muted-foreground" />
          </Show>
          <span class="font-semibold">{props.title}</span> <span class="text-muted-foreground">{props.note}</span>
        </button>
      </h2>
      <div id={id}>
        <Show when={props.open}>{props.children}</Show>
      </div>
    </section>
  )
}
