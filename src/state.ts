import { createMediaQuery, createPrefersDark } from "@solid-primitives/media"
import { makePersisted } from "@solid-primitives/storage"
import { createTimer } from "@solid-primitives/timer"
import { onBackButtonPress } from "@tauri-apps/api/app"
import { createContext, createEffect, createMemo, createSignal, flush, onSettled, useContext } from "solid-js"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { createClients } from "~/clients-state"
import * as backend from "~/lib/backend"
import { NO_FILTER } from "~/lib/clients"
import { connectionView } from "~/lib/connection"
import { emptySnapshot } from "~/lib/empty-snapshot"
import { type Place, type ScreenId, type Tab, type Trail, backTrail, currentTab, trailTo, trailToItem, visiblePlace } from "~/lib/nav"

const REFRESH_EVERY_MS = 15_000
const REFRESH_LIMIT_MS = 30_000

export const APPEARANCES = ["system", "light", "dark"] as const
export type Appearance = (typeof APPEARANCES)[number]

const unixNow = () => Date.now() / 1000

/** A choice that survives a restart. Anything unknown in the storage counts as `initial`. */
function stored<T extends string>(name: string, allowed: readonly T[], initial: T) {
  const [text, setText] = makePersisted(createSignal<string>(initial), {
    name,
    storage: localStorage,
    serialize: (value) => value,
    deserialize: (value) => value,
  })
  const choice = () => allowed.find((value) => value === text()) ?? initial
  return [choice, (value: string) => void setText(value)] as const
}

/** Everything the screens share. Call it once, inside the root component. */
export function createDeco() {
  const [snapshot, setSnapshot] = createSignal<UiSnapshot>(emptySnapshot())
  const [login, setLogin] = createSignal<SavedLoginView | null>(null)
  const [refreshing, setRefreshing] = createSignal(false)
  const [announcement, setAnnouncement] = createSignal("")
  const [now, setNow] = createSignal(unixNow())
  const [visible, setVisible] = createSignal(document.visibilityState === "visible")
  const [shownAtUnix, setShownAtUnix] = createSignal(0)

  const [appearance, setAppearance] = stored("deco-appearance", APPEARANCES, "system")
  // The choice itself belongs to the Connection screen, which is not built yet.
  const [autoRefresh] = stored("deco-auto-refresh", ["on", "off"], "on")

  const phone = createMediaQuery("(width < 600px), (height < 480px)")
  const rail = createMediaQuery("(width < 720px)")
  const wide = createMediaQuery("(width >= 1200px)")
  const prefersDark = createPrefersDark()

  const theme = createMemo(() => (appearance() === "system" ? (prefersDark() ? "dark" : "light") : appearance()))
  createEffect(theme, (name) => {
    document.documentElement.className = name
  })

  const view = createMemo(() =>
    connectionView(
      snapshot(),
      { refreshing: refreshing(), autoRefresh: autoRefresh() === "on", shownAtUnix: shownAtUnix() },
      now(),
    ),
  )

  // Refreshing

  let manual = false
  const stopRefreshing = () => {
    manual = false
    setRefreshing(false)
  }
  const show = (snap: UiSnapshot) => {
    setSnapshot(snap)
    setNow(unixNow())
    const announce = manual
    stopRefreshing()
    flush()
    if (announce) setAnnouncement(`Updated ${view().time}`)
  }
  const refresh = (byUser: boolean) => {
    if (refreshing() || snapshot().status === "disconnected" || snapshot().status === "connecting") return
    manual = byUser
    setAnnouncement("")
    setRefreshing(true)
    flush()
    // A refused read changes nothing here: the data keeps its time and grows old.
    backend.pull().catch(stopRefreshing)
  }
  // Not createTimer: with a changing delay, its timeout works only once.
  createEffect(refreshing, (running) => {
    if (!running) return
    const timer = setTimeout(stopRefreshing, REFRESH_LIMIT_MS)
    return () => clearTimeout(timer)
  })
  const waiting = createMemo(
    () => autoRefresh() === "on" && visible() && !refreshing() && snapshot().status === "connected",
  )
  createEffect(waiting, (isWaiting) => {
    if (!isWaiting) return
    const timer = setInterval(() => refresh(false), REFRESH_EVERY_MS)
    return () => clearInterval(timer)
  })
  createTimer(() => setNow(unixNow()), 5000, setInterval)

  onSettled(() => {
    const onVisibility = () => {
      const isVisible = document.visibilityState === "visible"
      setVisible(isVisible)
      if (!isVisible) return
      setShownAtUnix(unixNow())
      setNow(unixNow())
      if (autoRefresh() === "on") refresh(false)
    }
    document.addEventListener("visibilitychange", onVisibility)
    return () => document.removeEventListener("visibilitychange", onVisibility)
  })

  // Navigation

  const [trail, setTrail] = createSignal<Trail>(trailTo("overview"))
  const place = createMemo(() => visiblePlace(trail(), phone()))
  const tab = createMemo(() => currentTab(trail()))
  const canGoBack = createMemo(() => backTrail(trail(), phone()) !== null)
  let userMoved = false
  /** Scroll position and opener of each screen on the way, by its position in the trail. */
  const left: { scroll: number; opener: string | undefined }[] = []

  const content = () => document.getElementById("content")
  const go = (next: Trail, focusTitle: boolean) => {
    userMoved = true
    setTrail(next)
    flush()
    content()?.scrollTo(0, 0)
    if (focusTitle) document.querySelector<HTMLElement>("h1")?.focus()
  }
  /** From the navigation: the focus stays where it is. */
  const open = (screen: ScreenId) => go(trailTo(screen), false)
  /** From a link in the content. On a phone the new screen gets a Back button. */
  const push = (next: Place) => {
    const active = document.activeElement
    left[trail().length - 1] = {
      scroll: content()?.scrollTop ?? 0,
      opener: active instanceof HTMLElement ? active.dataset.opener : undefined,
    }
    go([...trail(), next], true)
  }
  const back = () => {
    const next = backTrail(trail(), phone())
    if (!next) return
    const from = next.length < trail().length ? left[next.length - 1] : undefined
    go(next, false)
    if (!from) return
    content()?.scrollTo(0, from.scroll)
    if (from.opener) {
      document.querySelector<HTMLElement>(`[data-opener="${CSS.escape(from.opener)}"]`)?.focus({ preventScroll: true })
    }
  }
  /** Chooses an item on a screen with a list and a detail. Next to the list, nothing else moves. */
  const choose = (item: string) => {
    if (phone()) return push({ screen: place().screen, item })
    userMoved = true
    setTrail(trailToItem(trail(), item))
  }
  const chooseTab = (next: Tab) => {
    if (trail().length === 1 && tab() === next) content()?.scrollTo(0, 0)
    else go([{ screen: next }], false)
  }

  const clients = createClients(snapshot, place, phone)
  /** Opens Clients with the clients of one Deco. */
  const openClientsOf = (unitMac: string) => {
    clients.setFilter({ ...NO_FILTER, unit: unitMac })
    push({ screen: "clients" })
  }

  // While a handler is registered, Android no longer leaves the app on Back.
  if (/Android/.test(navigator.userAgent)) {
    createEffect(canGoBack, (needed) => {
      if (!needed) return
      const listener = onBackButtonPress(back)
      return () => void listener.then((it) => it.unregister())
    })
  }

  // Start

  const [started, setStarted] = createSignal(false)
  onSettled(() => {
    let stop: (() => void) | undefined
    let disposed = false
    let received = false
    const start = async () => {
      stop = await backend.onSnapshot((snap) => {
        received = true
        show(snap)
      })
      if (disposed) return stop()
      const first = await backend.currentSnapshot()
      if (!received && !disposed) show(first)
      const saved = await backend.savedLogin()
      if (disposed) return
      setLogin(saved)
      if (!saved && !userMoved && snapshot().status === "disconnected") setTrail(trailTo("connection"))
    }
    start()
      .catch((error: unknown) => console.error("The app could not start:", error))
      .finally(() => setStarted(true))
    return () => {
      disposed = true
      stop?.()
    }
  })

  return {
    snapshot,
    login,
    view,
    started,
    announcement,
    refresh: () => refresh(true),
    appearance,
    setAppearance,
    autoRefresh,
    phone,
    rail,
    wide,
    trail,
    place,
    tab,
    canGoBack,
    open,
    push,
    back,
    choose,
    chooseTab,
    clients,
    openClientsOf,
  }
}

export type Deco = ReturnType<typeof createDeco>

export const DecoContext = createContext<Deco>()
export const useDeco = () => useContext(DecoContext)
