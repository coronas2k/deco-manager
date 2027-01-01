import { createMediaQuery } from "@solid-primitives/media"
import { onBackButtonPress } from "@tauri-apps/api/app"
import { createContext, createEffect, createMemo, createSignal, flush, useContext } from "solid-js"
import { createBrowserBack } from "~/browser-back"
import { clientName, NO_FILTER } from "~/lib/clients"
import { unitTitle } from "~/lib/format"
import { onWeb } from "~/lib/platform"
import { ALL, unitKey } from "~/lib/units"
import { createClients } from "~/old/clients-state"
import { type Place, type ScreenId, type Tab, type Trail, backTrail, currentTab, placeLabel, trailTo, trailToItem, visiblePlace } from "~/old/lib/nav"
import { createSession } from "~/session"

/** The session and the way through the screens. Call it once, inside the root component. */
export function createDeco() {
  const session = createSession({
    stateChanged: (focus) => moveFocusOn(focus),
    signedIn: () => {
      if (place().screen === "connection") open("overview")
    },
    nothingSaved: () => {
      if (!userMoved) setTrail(trailTo("connection"))
    },
  })
  const { snapshot, keyboardOpen } = session

  const small = createMediaQuery("(width < 600px), (height < 480px)")
  // The keyboard takes height away. That does not make a tablet a phone.
  const phone = createMemo<boolean>((before) => (keyboardOpen() && before !== undefined ? before : small()))
  const rail = createMediaQuery("(width < 720px)")
  const wide = createMediaQuery("(width >= 1200px)")
  const [logOpen, setLogOpen] = createSignal(false)

  /** After a change of state: to what needs an answer now, or off a control that is gone. */
  const moveFocusOn = (from: Element | null) => {
    flush()
    const first = document.querySelector<HTMLElement>("[data-focus-first]")
    if (first && (from === document.body || !from?.isConnected || content()?.contains(from))) first.focus()
    else if (from && !from.isConnected) document.querySelector("h1")?.focus({ preventScroll: true })
  }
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
    if (!focusTitle) return
    const first = document.querySelector<HTMLElement>("[data-focus-first]") ?? document.querySelector("h1")
    first?.focus()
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
  /** Open dialogs and lists, the newest last. Back closes them before it leads anywhere. */
  const [layers, setLayers] = createSignal<(() => void)[]>([])
  const addLayer = (close: () => void) => {
    setLayers((all) => [...all, close])
    return () => void setLayers((all) => all.filter((it) => it !== close))
  }
  const back = () => {
    const close = layers().at(-1)
    if (close) return close()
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
  /** On a phone, a chosen item has the screen to itself and names it. */
  const title = createMemo(() => {
    const { screen, item } = place()
    if (phone() && item !== undefined) {
      const chosen = screen === "clients" ? clients.chosen() : undefined
      if (chosen) return clientName(chosen.client)
      const unit = screen === "units" ? snapshot().units.find((it) => unitKey(it) === item) : undefined
      if (unit) return unitTitle(unit.nickname, unit.main)
      if (item === ALL) return "All Decos"
    }
    return placeLabel(place())
  })
  /** Opens Clients with the clients of one Deco. */
  const openClientsOf = (unitMac: string) => {
    clients.setFilter({ ...NO_FILTER, unit: unitMac })
    push({ screen: "clients" })
  }

  // While a handler is registered, Android no longer leaves the app on Back.
  if (onWeb) {
    const steps = createMemo(() => {
      let count = layers().length
      for (let next = backTrail(trail(), phone()); next; next = backTrail(next, phone())) count++
      return count
    })
    createBrowserBack(steps, back)
  } else if (/Android/.test(navigator.userAgent)) {
    createEffect(() => canGoBack() || layers().length > 0, (needed) => {
      if (!needed) return
      const listener = onBackButtonPress(back)
      return () => void listener.then((it) => it.unregister())
    })
  }

  return {
    ...session,
    logOpen,
    setLogOpen,
    addLayer,
    phone,
    rail,
    wide,
    trail,
    place,
    title,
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
