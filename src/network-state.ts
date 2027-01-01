import { type Accessor, createSignal } from "solid-js"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

/** What the page Network remembers while the app runs. */
export function createNetwork(_snapshot: Accessor<UiSnapshot>, _refreshed: Accessor<number>) {
  /** The link whose devices stand out, as `connLabel` names it. */
  const [highlight, setHighlight] = createSignal<string | null>(null)
  return {
    highlight,
    setHighlight,
    /** Opens the count behind which this device stands, if it does. */
    reveal: (_deviceKey: string) => {},
  }
}
