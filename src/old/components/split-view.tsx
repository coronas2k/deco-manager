import type { JSX } from "@solidjs/web"
import { createEffect, Show } from "solid-js"
import { ScrollRegion } from "~/old/components/scroll-region"
import { useDeco } from "~/old/state"

/**
 * A list and the detail of its chosen item: next to each other, or in a narrow
 * window below each other. Both scroll on their own. A phone shows one of them.
 */
export function SplitView(props: {
  /** Names the detail for screen readers. */
  label: string
  /** The detail starts at its top when this changes. */
  item: string | undefined
  list: JSX.Element
  detail: JSX.Element
}) {
  const deco = useDeco()
  return (
    <Show
      when={!deco.phone()}
      fallback={
        <Show when={deco.place().item !== undefined} fallback={props.list}>
          {props.detail}
        </Show>
      }
    >
      <Panes {...props} />
    </Show>
  )
}

function Panes(props: Parameters<typeof SplitView>[0]) {
  const deco = useDeco()
  let detail: HTMLElement | undefined
  createEffect(
    () => props.item,
    () => detail?.scrollTo(0, 0),
  )
  return (
    <div
      data-split
      class={[
        "grid h-full min-h-0",
        deco.rail()
          ? "grid-cols-1 grid-rows-2"
          : "grid-cols-[19.5rem_minmax(0,1fr)] pane:grid-cols-[21.25rem_minmax(0,1fr)] wide:grid-cols-[26rem_minmax(0,1fr)]",
      ]}
    >
      <div
        class={[
          "scroll-area min-h-0 min-w-0 scroll-pt-12 has-[select]:scroll-pt-36 pointer-coarse:has-[select]:scroll-pt-46 border-border pb-4 pl-3",
          deco.rail() ? "border-b pr-3" : "border-r pr-1",
        ]}
      >
        {props.list}
      </div>
      <ScrollRegion
        ref={(it) => (detail = it)}
        label={props.label}
        class="scroll-area min-h-0 min-w-0 px-6 pt-5 pb-8 wide:px-8 wide:pt-6"
      >
        <div class="max-w-[44rem]">{props.detail}</div>
      </ScrollRegion>
    </div>
  )
}
