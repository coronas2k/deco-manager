import type { Accessor } from "solid-js"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

/** What the page Devices remembers while the app runs: the order and the filters. */
export function createDevices(_snapshot: Accessor<UiSnapshot>, _refreshed: Accessor<number>) {
  return {
    /** After Disconnect and "Forget saved login": another home has other Decos. */
    clearFilters: () => {},
  }
}
