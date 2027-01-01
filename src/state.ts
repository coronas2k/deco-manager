import { createMediaQuery, createPrefersDark } from "@solid-primitives/media"
import { makePersisted } from "@solid-primitives/storage"
import { createTimer } from "@solid-primitives/timer"
import { onBackButtonPress } from "@tauri-apps/api/app"
import { createContext, createEffect, createMemo, createSignal, flush, onSettled, useContext } from "solid-js"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { createBrowserBack } from "~/browser-back"
import { createClients } from "~/clients-state"
import { createDiscovery } from "~/discovery"
import { createKeyboardWatch } from "~/keyboard"
import * as backend from "~/lib/backend"
import { clientName, NO_FILTER } from "~/lib/clients"
import { connectionView, countdown } from "~/lib/connection"
import { emptySnapshot } from "~/lib/empty-snapshot"
import { unitTitle } from "~/lib/format"
import { type Place, type ScreenId, type Tab, type Trail, backTrail, currentTab, placeLabel, trailTo, trailToItem, visiblePlace } from "~/lib/nav"
import { isPhoneSystem, onWeb } from "~/lib/platform"
import { ALL, unitKey } from "~/lib/units"
import { createSettings } from "~/settings-state"

// How often the interface asks; the session serves from cache within its 30 s
// window, and asking at 30 s could miss the window and leave data 60 s old.
const REFRESH_EVERY_MS = 15_000
const REFRESH_LIMIT_MS = 30_000

const APPEARANCES = ["system", "light", "dark"] as const
export type Appearance = (typeof APPEARANCES)[number]

const AUTO_REFRESH = ["on", "off"] as const
export type AutoRefresh = (typeof AUTO_REFRESH)[number]

// In a browser the server takes care of the session: it knows all pages.
const phoneSystem = !onWeb && isPhoneSystem(navigator.userAgent, navigator.maxTouchPoints)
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
  const [returning, setReturning] = createSignal(false)
  const [announcement, setAnnouncement] = createSignal("")
  const [now, setNow] = createSignal(unixNow())
  const [visible, setVisible] = createSignal(document.visibilityState === "visible")
  const [shownAtUnix, setShownAtUnix] = createSignal(0)
  /** Only on the web: the server of this page does not answer. */
  const [serverGone, setServerGone] = createSignal(false)

  const [appearance, setAppearance] = stored("deco-appearance", APPEARANCES, "system")
  const [autoRefresh, setAutoRefresh] = stored("deco-auto-refresh", AUTO_REFRESH, "on")

  const keyboardOpen = createKeyboardWatch()
  const small = createMediaQuery("(width < 600px), (height < 480px)")
  // The keyboard takes height away. That does not make a tablet a phone.
  const phone = createMemo<boolean>((before) => (keyboardOpen() && before !== undefined ? before : small()))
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
      {
        refreshing: refreshing(),
        returning: returning(),
        serverGone: serverGone(),
        autoRefresh: autoRefresh() === "on",
        shownAtUnix: shownAtUnix(),
      },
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
    const before = { state: view().state, focus: document.activeElement }
    setSnapshot(snap)
    // The answer to leaving can arrive after the return. It is not the new connection yet.
    if (snap.status !== "disconnected" || snap.connection.state) setReturning(false)
    setNow(unixNow())
    // A refresh can first have to connect again. Then it goes on.
    const announce = manual && snap.status === "connected"
    if (snap.status !== "connecting") stopRefreshing()
    flush()
    if (announce) setAnnouncement(`Updated ${view().time}`)
    if (signingIn) finishSignIn(snap)
    // On the web, somebody else can have signed in to the Deco.
    else if (onWeb && snap.status === "connected" && before.state !== view().state) void readLogin()
    if (view().state === before.state) return
    // What was refused before is over. A refused step does not change the state.
    setProblem("")
    moveFocusOn(before.focus)
  }
  const reachable = (is: boolean) => {
    if (is !== serverGone()) return
    const focus = document.activeElement
    stopRefreshing()
    setServerGone(!is)
    setProblem("")
    setNow(unixNow())
    moveFocusOn(focus)
    if (is) void readLogin()
  }
  /** After a change of state: to what needs an answer now, or off a control that is gone. */
  const moveFocusOn = (from: Element | null) => {
    flush()
    const first = document.querySelector<HTMLElement>("[data-focus-first]")
    if (first && (from === document.body || !from?.isConnected || content()?.contains(from))) first.focus()
    else if (from && !from.isConnected) document.querySelector("h1")?.focus({ preventScroll: true })
  }
  const canRefresh = createMemo(() => ["connected", "stale", "failed", "refreshing"].includes(view().state))
  const refresh = (byUser: boolean) => {
    if (refreshing() || !canRefresh()) return
    manual = byUser
    setAnnouncement("")
    if (byUser) setProblem("")
    setRefreshing(true)
    flush()
    // A refused read changes nothing here: the data keeps its time and grows old.
    backend.pull(byUser).catch(stopRefreshing)
  }
  // Not createTimer: with a changing delay, its timeout works only once.
  createEffect(refreshing, (running) => {
    if (!running) return
    const timer = setTimeout(stopRefreshing, REFRESH_LIMIT_MS)
    return () => clearTimeout(timer)
  })
  const waiting = createMemo(
    () => autoRefresh() === "on" && visible() && (view().state === "connected" || view().state === "stale"),
  )
  createEffect(waiting, (isWaiting) => {
    if (!isWaiting) return
    const timer = setInterval(() => refresh(false), REFRESH_EVERY_MS)
    return () => clearInterval(timer)
  })
  createTimer(() => setNow(unixNow()), 5000, setInterval)

  // The countdown needs every second. Nothing else does.
  createEffect(
    () => snapshot().connection.state === "waiting" && visible(),
    (counts) => {
      if (!counts) return
      setNow(unixNow())
      const timer = setInterval(() => setNow(unixNow()), 1000)
      return () => clearInterval(timer)
    },
  )
  const retryIn = createMemo(() => countdown(snapshot().connection.retry_at_unix, now()))

  // The router has one admin session, and the TP-Link app may be opened next on
  // the same phone. A computer keeps its session while the window is hidden.
  let away = false
  let leftSession = false
  const leaveScreen = () => {
    // The user's own pause lasts across this: the session knows both. It also hears
    // of it without a session, because a saved login may be about to start one.
    away = true
    leftSession = view().state !== "signed-out"
    stopRefreshing()
    backend.pauseSession(true).catch(() => {})
  }
  const returnToScreen = () => {
    if (!away) return
    away = false
    setReturning(leftSession)
    backend.resumeSession().catch(() => setReturning(false))
  }
  createEffect(returning, (isReturning) => {
    if (!isReturning) return
    const timer = setTimeout(() => setReturning(false), REFRESH_LIMIT_MS)
    return () => clearTimeout(timer)
  })

  onSettled(() => {
    const onVisibility = () => {
      const isVisible = document.visibilityState === "visible"
      setVisible(isVisible)
      if (!isVisible) return void (phoneSystem && leaveScreen())
      setShownAtUnix(unixNow())
      setNow(unixNow())
      if (phoneSystem) returnToScreen()
      else if (autoRefresh() === "on") refresh(false)
    }
    document.addEventListener("visibilitychange", onVisibility)
    return () => document.removeEventListener("visibilitychange", onVisibility)
  })

  // The connection. Each step is one request of the user; nothing here tries again by itself.

  const [problem, setProblem] = createSignal("")
  // What the user typed stays while the app runs. The password never comes here.
  const [address, setAddress] = createSignal<string>(() => login()?.host ?? "")
  const [email, setEmail] = createSignal<string>(() => login()?.email ?? "")
  const discovery = createDiscovery()
  const [logOpen, setLogOpen] = createSignal(false)
  let signingIn = false
  let acting = false
  const act = async (command: () => Promise<void>): Promise<boolean> => {
    if (acting) return false
    acting = true
    setProblem("")
    try {
      await command()
      return true
    } catch (error) {
      // Every command answers with a fixed sentence.
      setProblem(typeof error === "string" ? error : "Try again.")
      return false
    } finally {
      acting = false
    }
  }
  const connect = async (password: string | null) => {
    signingIn = true
    const accepted = await act(() => backend.connect(address().trim(), email().trim(), password))
    if (accepted) return
    signingIn = false
    // Somebody else can have made the server forget the login.
    if (onWeb) void readLogin()
  }
  const readLogin = async () => {
    // Without an answer from the login store, what we know stays.
    const saved = await backend.savedLogin().catch(() => login())
    setLogin(saved)
  }
  const finishSignIn = (snap: UiSnapshot) => {
    if (snap.connection.state || snap.status === "failed") signingIn = false
    else if (snap.status === "connected") {
      signingIn = false
      void readLogin()
      if (place().screen === "connection") open("overview")
    }
  }
  const forgetLogin = async () => {
    if (!(await act(backend.forgetLogin))) return
    const from = document.activeElement
    await readLogin()
    moveFocusOn(from)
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

  const settings = createSettings(snapshot)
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
      }, reachable)
      if (disposed) return stop()
      const first = await backend.currentSnapshot()
      if (!received && !disposed) show(first)
      const saved = await backend.savedLogin()
      if (disposed) return
      setLogin(saved)
      flush()
      if (!saved && !userMoved && snapshot().status === "disconnected") setTrail(trailTo("connection"))
    }
    start()
      .catch((error: unknown) => {
        // On the web this is a server that does not answer, and the banner says so.
        if (!onWeb) console.error("The app could not start:", error)
      })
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
    canRefresh,
    retryIn,
    problem,
    address,
    setAddress,
    email,
    setEmail,
    connect,
    disconnect: () => act(backend.disconnect),
    pause: () => act(() => backend.pauseSession(false)),
    resume: () => act(backend.resumeSession),
    trust: (fingerprint: string) => act(() => backend.trustHostKey(fingerprint)),
    forgetLogin,
    discovery,
    logOpen,
    setLogOpen,
    appearance,
    setAppearance,
    autoRefresh,
    setAutoRefresh,
    keyboardOpen,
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
    settings,
    clients,
    openClientsOf,
  }
}

export type Deco = ReturnType<typeof createDeco>

export const DecoContext = createContext<Deco>()
export const useDeco = () => useContext(DecoContext)
