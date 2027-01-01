import { type Accessor, createMemo, createSignal } from "solid-js"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { type Choice, devicesOf, type FilterKey, filtered, type Filters, NO_FILTERS, type Sort, type SortKey, toggled } from "~/lib/device-table"

/** What the page Devices remembers while the app runs: the order and the filters. */
export function createDevices(snapshot: Accessor<UiSnapshot>, refreshed: Accessor<number>) {
  const [sort, setSort] = createSignal<Sort>({ key: "name", turned: false })
  const [filters, setFilters] = createSignal<Filters>(NO_FILTERS)
  const [offlineOpen, setOfflineOpen] = createSignal(false)
  const all = createMemo(() => devicesOf(snapshot()))
  return {
    all,
    /** Until this is another one, the rows keep their places. */
    occasion: createMemo(() => ({ sort: sort(), filters: filters(), refreshed: refreshed() })),
    sort,
    /** A column sorts in its own direction first. */
    sortBy: (key: SortKey) => void setSort({ key, turned: false }),
    /** A second press on the same header turns the order round. */
    pressHeader: (key: SortKey) => void setSort((now) => ({ key, turned: now.key === key && !now.turned })),
    /** Whether the offline devices are shown, below the count that stands for them. */
    offlineOpen,
    setOfflineOpen,
    filters,
    filtered: () => filtered(filters()),
    toggle: (key: FilterKey, choice: Choice) => void setFilters((now) => toggled(now, key, choice)),
    clearFilters: () => void setFilters(NO_FILTERS),
    /** After Disconnect and "Forget saved login": another home has other Decos. */
    startAgain: () => {
      setFilters(NO_FILTERS)
      setOfflineOpen(false)
    },
  }
}
