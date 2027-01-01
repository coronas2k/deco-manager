import type { JSX } from "@solidjs/web"
import { createUniqueId, Show } from "solid-js"
import { IconChevronDown, IconChevronRight } from "~/old/components/icons"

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
            "flex h-9 w-full items-center gap-2 rounded-md text-left hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent pointer-coarse:h-12",
            props.class,
          ]}
        >
          <Show when={props.open} fallback={<IconChevronRight size={16} class="text-muted-foreground" />}>
            <IconChevronDown size={16} class="text-muted-foreground" />
          </Show>
          <span>
            <span class="text-heading font-semibold">{props.title}</span>{" "}
            <span class="ml-1 text-muted-foreground">{props.note}</span>
          </span>
        </button>
      </h2>
      <div id={id}>
        <Show when={props.open}>{props.children}</Show>
      </div>
    </section>
  )
}
