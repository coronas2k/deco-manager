import type { JSX } from "@solidjs/web"
import { type Accessor, For, Show } from "solid-js"
import { ScrollRegion } from "~/components/scroll-region"
import { useDeco } from "~/state"

/** A list and the details of the chosen item. A phone shows one of them at a time. */
export function SplitView(props: { list: JSX.Element; detail: JSX.Element }) {
  const deco = useDeco()
  return (
    <Show
      when={deco.phone()}
      fallback={
        <div class="split-view">
          <div>{props.list}</div>
          <ScrollRegion label="Details">{props.detail}</ScrollRegion>
        </div>
      }
    >
      <Show when={deco.place().item === undefined} fallback={props.detail}>
        {props.list}
      </Show>
    </Show>
  )
}

type ChoiceListProps<T> = {
  label: string
  items: T[]
  itemKey: (item: T) => string
  /** The key of the item whose details are shown. */
  chosen: string | undefined
  children: (item: Accessor<T>) => JSX.Element
}

/** The items of a split view. Rows hold no buttons of their own. */
export function ChoiceList<T>(props: ChoiceListProps<T>) {
  const deco = useDeco()
  return (
    <Show when={deco.phone()} fallback={<Options {...props} />}>
      <ul aria-label={props.label}>
        <For each={props.items} keyed={props.itemKey}>
          {(item) => (
            <li class="border-b border-border last:border-b-0">
              <button
                type="button"
                data-opener={props.itemKey(item())}
                onClick={() => deco.choose(props.itemKey(item()))}
                class="flex min-h-13 w-full items-center gap-3 py-1.5 text-left hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent"
              >
                {props.children(item)}
              </button>
            </li>
          )}
        </For>
      </ul>
    </Show>
  )
}

/** One stop for Tab. The arrow keys, Home and End move and choose at once. */
function Options<T>(props: ChoiceListProps<T>) {
  const deco = useDeco()
  let list!: HTMLDivElement
  const keys = () => props.items.map(props.itemKey)
  const tabStop = () => (props.chosen !== undefined && keys().includes(props.chosen) ? props.chosen : keys()[0])
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return
    const at = [...list.children].indexOf(document.activeElement!)
    const last = keys().length - 1
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: last, Enter: at, " ": at }[event.key]
    if (at < 0 || to === undefined) return
    event.preventDefault()
    const next = Math.min(Math.max(to, 0), last)
    deco.choose(keys()[next])
    ;(list.children[next] as HTMLElement).focus()
  }
  return (
    <div ref={list} role="listbox" aria-label={props.label} onKeyDown={onKeyDown}>
      <For each={props.items} keyed={props.itemKey}>
        {(item) => {
          const key = () => props.itemKey(item())
          return (
            <div
              role="option"
              aria-selected={key() === props.chosen ? "true" : "false"}
              tabindex={key() === tabStop() ? 0 : -1}
              onClick={() => deco.choose(key())}
              class={[
                "choice group flex min-h-13 cursor-default items-center gap-3 px-3 py-1.5 select-none focus-visible:-outline-offset-2",
                key() === props.chosen && "marker before:inset-y-2 before:left-0 before:w-0.75",
              ]}
            >
              {props.children(item)}
            </div>
          )
        }}
      </For>
    </div>
  )
}
