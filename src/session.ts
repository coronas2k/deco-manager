import { createPrefersDark } from "@solid-primitives/media"
import { makePersisted } from "@solid-primitives/storage"
import { createTimer } from "@solid-primitives/timer"
import { createEffect, createMemo, createSignal, flush, onSettled } from "solid-js"
import type { SavedLoginView } from "~/bindings/SavedLoginView"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { createDiscovery } from "~/discovery"
import { createKeyboardWatch } from "~/keyboard"
import * as backend from "~/lib/backend"
import { connectionView, countdown } from "~/lib/connection"
import { emptySnapshot } from "~/lib/empty-snapshot"
import { isPhoneSystem, onWeb } from "~/lib/platform"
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

/** What the session tells the layout. It decides what is on screen and what gets the focus. */
export type Layout = {
  /** The state changed. `focus` had the focus before, and may be gone by now. */
  stateChanged: (focus: Element | null) => void
  /** The user signed in, in this page. */
  signedIn: () => void
  /** The app started without a login and without data. */
  nothingSaved: () => void
}

/**
 * The connection to the router as the app sees it: the last snapshot, refreshing, signing in,
 * leaving and returning. It knows no screens.
 */
export function createSession(layout: Layout) {
  const [snapshot, setSnapshot] = createSignal<UiSnapshot>(emptySnapshot())
  // The same login read again must not replace what the user typed: address and email start from it.
  const [login, setLogin] = createSignal<SavedLoginView | null>(null, {
    equals: (a, b) => a?.host === b?.host && a?.email === b?.email,
  })
  const [refreshing, setRefreshing] = createSignal(false)
  const [returning, setReturning] = createSignal(false)
  const [announcement, setAnnouncement] = createSignal("")
  /** How often a press on Refresh has brought new data. Lists sort again only then. */
  const [refreshed, setRefreshed] = createSignal(0)
  const [now, setNow] = createSignal(unixNow())
  const [visible, setVisible] = createSignal(document.visibilityState === "visible")
  const [shownAtUnix, setShownAtUnix] = createSignal(0)
  /** Only on the web: the server of this page does not answer. */
  const [serverGone, setServerGone] = createSignal(false)

  const [appearance, setAppearance] = stored("deco-appearance", APPEARANCES, "system")
  const [autoRefresh, setAutoRefresh] = stored("deco-auto-refresh", AUTO_REFRESH, "on")

  const keyboardOpen = createKeyboardWatch()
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
    if (announce) {
      setAnnouncement(`Updated ${view().time}`)
      setRefreshed((times) => times + 1)
    }
    if (signingIn) finishSignIn(snap)
    // On the web, somebody else can have signed in to the Deco.
    else if (onWeb && snap.status === "connected" && before.state !== view().state) void readLogin()
    if (view().state === before.state) return
    // What was refused before is over. A refused step does not change the state.
    setProblem("")
    layout.stateChanged(before.focus)
  }
  const reachable = (is: boolean) => {
    if (is !== serverGone()) return
    const focus = document.activeElement
    stopRefreshing()
    setServerGone(!is)
    setProblem("")
    setNow(unixNow())
    layout.stateChanged(focus)
    if (is) void readLogin()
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
  /** False when the command was refused, and so nothing was tried. */
  const connect = async (password: string | null) => {
    signingIn = true
    const accepted = await act(() => backend.connect(address().trim(), email().trim(), password))
    if (accepted) return true
    signingIn = false
    // Somebody else can have made the server forget the login.
    if (onWeb) void readLogin()
    return false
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
      layout.signedIn()
    }
  }
  const forgetLogin = async () => {
    if (!(await act(backend.forgetLogin))) return
    const from = document.activeElement
    await readLogin()
    layout.stateChanged(from)
  }

  const settings = createSettings(snapshot)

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
      if (!saved && snapshot().status === "disconnected") layout.nothingSaved()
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
    refreshed,
    now,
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
    appearance,
    setAppearance,
    autoRefresh,
    setAutoRefresh,
    keyboardOpen,
    settings,
  }
}
