import type { JSX } from "@solidjs/web"
import { type Accessor, createEffect, createMemo, For, getOwner, runWithOwner, Show } from "solid-js"
import { useDeco } from "~/old/state"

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
      <Links {...props} />
    </Show>
  )
}

/**
 * Every row is built once and kept as long as the list. To build hundreds of rows
 * takes longer than the time between two letters in the search field.
 */
function createRows<T>(props: ChoiceListProps<T>, build: (item: Accessor<T>, key: string) => JSX.Element) {
  const owner = getOwner()
  const items = createMemo(() => new Map(props.items.map((item) => [props.itemKey(item), item])))
  const keys = createMemo(() => [...items().keys()])
  const rows = new Map<string, JSX.Element>()
  const row = (key: string) => {
    if (!rows.has(key)) {
      rows.set(
        key,
        runWithOwner(owner, () => {
          // A row that is not in the list now keeps its last values.
          const item = createMemo<T>((before) => (items().has(key) ? items().get(key)! : before!))
          return build(item, key)
        }),
      )
    }
    return rows.get(key)
  }
  return { keys, row }
}

function Links<T>(props: ChoiceListProps<T>) {
  const deco = useDeco()
  const { keys, row } = createRows(props, (item, key) => (
    <li class="border-b border-border last:border-b-0">
      <button
        type="button"
        data-opener={key}
        onClick={() => deco.choose(key)}
        class="flex min-h-13 w-full items-center gap-3 py-1.5 text-left hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent"
      >
        {props.children(item)}
      </button>
    </li>
  ))
  return (
    <ul aria-label={props.label}>
      <For each={keys()}>{(key) => row(key)}</For>
    </ul>
  )
}

/** One stop for Tab. The arrow keys, Home and End move and choose at once. */
function Options<T>(props: ChoiceListProps<T>) {
  const deco = useDeco()
  let list!: HTMLDivElement
  const { keys, row } = createRows(props, (item, key) => (
    <div
      role="option"
      aria-selected={key === props.chosen ? "true" : "false"}
      tabindex={key === tabStop() ? 0 : -1}
      onClick={() => deco.choose(key)}
      class={[
        "choice group flex min-h-13 cursor-default items-center gap-3 px-3 py-1.5 select-none focus-visible:-outline-offset-2",
        key === props.chosen && "marker before:inset-y-2 before:left-0 before:w-0.75",
      ]}
    >
      {props.children(item)}
    </div>
  ))
  const tabStop = createMemo(() =>
    props.chosen !== undefined && keys().includes(props.chosen) ? props.chosen : keys()[0],
  )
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
  // A row that moves to another place in the page loses the focus.
  createEffect(
    () => ({ order: keys(), focused: list?.contains(document.activeElement) }),
    ({ focused }) => {
      if (!focused || list.contains(document.activeElement)) return
      list.querySelector<HTMLElement>('[tabindex="0"]')?.focus({ preventScroll: true })
    },
  )
  return (
    <div ref={list} role="listbox" aria-label={props.label} onKeyDown={onKeyDown}>
      <For each={keys()}>{(key) => row(key)}</For>
    </div>
  )
}
