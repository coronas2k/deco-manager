import { type Accessor, createMemo, createSignal } from "solid-js"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { flowOf, linksInUse, type Order, orderOf, readHome } from "~/lib/flow"

/** What the page Network remembers while the app runs. */
export function createNetwork(snapshot: Accessor<UiSnapshot>, refreshed: Accessor<number>) {
  /** The link whose devices stand out, as `connLabel` names it. */
  const [highlight, setHighlight] = createSignal<string | null>(null)
  /** The counts that the user opened or closed, by the key of the Deco. */
  const [opened, setOpened] = createSignal<Record<string, boolean>>({})
  const setOpen = (key: string, open: boolean) => void setOpened((all) => ({ ...all, [key]: open }))

  const home = createMemo(() => readHome(snapshot()))
  const links = createMemo(() => linksInUse(home().clients))
  let order: Accessor<Order> | undefined
  return {
    /** The Decos in the order of the flow, and every device once. */
    home,
    /** The flow, sorted when the page calls this, and again after a press on Refresh. */
    openFlow: () => {
      const sorted = createMemo<{ turn: number; order: Order }>((before) => {
        const turn = refreshed()
        return { turn, order: orderOf(home(), before?.turn === turn ? before.order : undefined) }
      })
      order = () => sorted().order
      return createMemo(() => flowOf(home(), sorted().order))
    },
    links,
    /** Nothing, once no device uses that link any more: its button is gone then. */
    highlight: () => (links().length > 1 && links().some((it) => it.label === highlight()) ? highlight() : null),
    setHighlight,
    opened,
    setOpen,
    /** Opens the count behind which this device stands, if it does. */
    reveal: (deviceKey: string) => {
      for (const [key, { rest }] of order?.().groups ?? []) if (rest.includes(deviceKey)) setOpen(key, true)
    },
  }
}
