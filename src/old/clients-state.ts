import { type Accessor, createEffect, createMemo, createSignal } from "solid-js"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { clientGroups, type Filter, firstSort, NO_FILTER, type Sort } from "~/lib/clients"
import type { Place } from "~/old/lib/nav"
import { clientKey } from "~/lib/overview"

export type ChosenClient = {
  key: string
  client: UiClient
  /** The Deco no longer lists it. These are its last values. */
  gone: boolean
}

/** What the Clients screen remembers while the app runs. */
export function createClients(snapshot: Accessor<UiSnapshot>, place: Accessor<Place>, phone: Accessor<boolean>) {
  const [filter, setFilter] = createSignal<Filter>(NO_FILTER)
  const [sort, setSort] = createSignal<Sort>(firstSort("name"))
  const groups = createMemo(() => clientGroups(snapshot(), filter(), sort()))

  // The offline group opens by itself when what the user looks for is inside.
  const [onlineOpen, setOnlineOpen] = createSignal(true)
  const [offlineOpen, setOfflineOpen] = createSignal(false)
  const [blockedOpen, setBlockedOpen] = createSignal(false)
  const lookedFor = createMemo(
    () => filter().status === "offline" || (filter().text.trim() !== "" && groups().offline.length > 0),
  )
  const [closedAgain, setClosedAgain] = createSignal(() => {
    lookedFor()
    return false
  })
  const open = {
    online: onlineOpen,
    offline: () => (lookedFor() ? !closedAgain() : offlineOpen()),
    blocked: blockedOpen,
  }
  const toggle = {
    online: () => setOnlineOpen(!onlineOpen()),
    offline: () => (lookedFor() ? setClosedAgain(!closedAgain()) : setOfflineOpen(!offlineOpen())),
    blocked: () => setBlockedOpen(!blockedOpen()),
  }

  /** The rows on screen, from top to bottom. */
  const firstRow = createMemo(() => {
    const row = [...(open.online() ? groups().online : []), ...(open.offline() ? groups().offline : [])].at(0)
    return row && clientKey(row)
  })
  const byKey = createMemo(() => new Map(snapshot().clients.map((client) => [clientKey(client), client])))

  const here = () => place().screen === "clients"
  const [lastKey, setLastKey] = createSignal<string>()
  // Next to a list, something is always chosen. A phone starts with the list alone.
  const wanted = createMemo(() => {
    if (snapshot().pulled_at_unix === null) return undefined
    if (!here()) return lastKey()
    return place().item ?? lastKey() ?? (phone() ? undefined : firstRow())
  })
  createEffect(wanted, (key) => void setLastKey(key))

  const chosen = createMemo<ChosenClient | undefined>((before) => {
    const key = wanted()
    if (key === undefined) return undefined
    const client = byKey().get(key)
    if (client) return { key, client, gone: false }
    return before?.key === key ? { ...before, gone: true } : undefined
  })

  return {
    filter,
    setFilter: (changes: Partial<Filter>) => setFilter({ ...filter(), ...changes }),
    sort,
    setSort,
    groups,
    open,
    toggle,
    chosen,
  }
}
