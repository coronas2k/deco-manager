import { onBackButtonPress } from "@tauri-apps/api/app"
import { createContext, createEffect, createMemo, createSignal, flush, onSettled, useContext } from "solid-js"
import { createBrowserBack } from "~/browser-back"
import { createDevices } from "~/devices-state"
import { flowForm, panelOver } from "~/lib/columns"
import { isAccessPoint } from "~/lib/mode"
import { backStep, backSteps, type Open, type PageId, stageFor } from "~/lib/pages"
import { onWeb } from "~/lib/platform"
import type { ListId } from "~/lib/settings-rows"
import { createNetwork } from "~/network-state"
import { createSession } from "~/session"
import { createSettingsPage } from "~/settings-page"

/** What the panel shows. `key` is `clientKey` of a device or `unitKey` of a Deco. */
export type Choice = { kind: "device" | "deco"; key: string } | { kind: "connection" }
/** A page with a Back button. The log is one only where there is no menu, and so no Settings. */
export type Sub = { kind: "about" } | { kind: "log" } | { kind: "list"; list: ListId } | { kind: "apps" }

/** The value of `data-opener` on the control that opens this choice. It gets the focus back. */
export const openerOf = (choice: Choice) => (choice.kind === "connection" ? "connection" : `${choice.kind}:${choice.key}`)

/** How long the app waits for a locked login store before it offers the sign-in form. */
const LOGIN_STORE_MS = 2000

/** The session and the way through the pages. Call it once, inside the root component. */
export function createDeco() {
  const session = createSession({
    stateChanged: (focus) => stateChanged(focus),
    signedIn: () => go("network"),
    // The sign-in page shows itself.
    nothingSaved: () => {},
  })
  const { snapshot, view, keyboardOpen } = session

  // The window

  const measure = () => ({ width: innerWidth, height: innerHeight })
  const [size, setSize] = createSignal(measure())
  onSettled(() => {
    const resized = () => setSize(measure())
    window.addEventListener("resize", resized)
    return () => window.removeEventListener("resize", resized)
  })
  const width = createMemo(() => size().width)
  // The keyboard takes height away. That does not make a tablet a phone.
  const phone = createMemo<boolean>((before) => {
    const small = size().width <= 720 || size().height < 480
    return keyboardOpen() && before !== undefined ? before : small
  })
  const markRoot = (is: boolean) => void document.documentElement.toggleAttribute("data-phone", is)
  markRoot(phone())
  createEffect(phone, markRoot)

  // Which page a state shows

  const [reading, setReading] = createSignal(false)
  const [signingIn, setSigningIn] = createSignal(false)
  const [waited, setWaited] = createSignal(false)
  onSettled(() => {
    const timer = setTimeout(() => setWaited(true), LOGIN_STORE_MS)
    return () => clearTimeout(timer)
  })
  const stage = createMemo(() =>
    stageFor({
      state: view().state,
      hasData: view().hasData,
      started: session.started() || waited(),
      reading: reading(),
      signingIn: signingIn(),
    }),
  )
  /** The data on the pages is old: numbers are muted, and no setting has a switch. */
  const past = () => view().outdated

  // Moving around

  const [page, setPage] = createSignal<PageId>("network")
  const [sub, setSub] = createSignal<Sub | null>(null)
  const [chosen, setChosen] = createSignal<Choice | null>(null)
  const [question, setQuestion] = createSignal<string | null>(null)
  const [findOpen, setFindOpen] = createSignal(false)
  /** Open menus and lists, the newest last. */
  const [menus, setMenus] = createSignal<(() => void)[]>([])

  const content = () => document.getElementById("content")
  const title = () => document.querySelector<HTMLElement>("main h1")
  const focusOn = (opener: string | undefined) => {
    if (!opener) return false
    const all = document.querySelectorAll<HTMLElement>(`[data-opener="${CSS.escape(opener)}"]`)
    const visible = [...all].find((it) => it.getClientRects().length > 0)
    visible?.focus({ preventScroll: true })
    return visible !== undefined
  }
  const closeAll = () => {
    setChosen(null)
    setQuestion(null)
    setFindOpen(false)
  }

  /** From the menu, a shortcut or Find: the focus stays where it is. */
  const go = (next: PageId) => {
    setPage(next)
    setSub(null)
    closeAll()
    flush()
    content()?.scrollTo(0, 0)
  }
  /** The menu. The current item first closes what lies over its page, then goes to the top. */
  const choosePage = (next: PageId) => {
    if (next === page() && sub() === null && chosen()) return closePanel()
    go(next)
  }
  /** What the page under a page with Back looked like. */
  let left: { scroll: number; opener: string } | undefined
  /** `opener` is the `data-opener` of the row that opens it. */
  const openSub = (next: Sub, opener: string) => {
    left = { scroll: content()?.scrollTop ?? 0, opener }
    closeAll()
    setSub(next)
    flush()
    content()?.scrollTo(0, 0)
    title()?.focus({ preventScroll: true })
  }
  const closeSub = () => {
    setSub(null)
    closeAll()
    flush()
    content()?.scrollTo(0, left?.scroll ?? 0)
    if (!focusOn(left?.opener)) title()?.focus({ preventScroll: true })
    left = undefined
  }

  /** Opens the panel, or closes it if it shows this already. */
  const choose = (next: Choice) => {
    const now = chosen()
    if (now && openerOf(now) === openerOf(next)) return closePanel()
    setQuestion(null)
    setChosen(next)
    flush()
    // On a computer the focus stays, so that the arrow and Tab keys go on from the row.
    if (phone()) document.querySelector<HTMLElement>(".panel h2")?.focus()
  }
  const closePanel = () => {
    const was = chosen()
    setQuestion(null)
    setChosen(null)
    flush()
    if (was) focusOn(openerOf(was))
  }
  const ask = (id: string) => void setQuestion(id)
  /** `opener` is the `data-opener` of the control that asked. */
  const cancelQuestion = () => {
    const was = question()
    setQuestion(null)
    flush()
    if (was) focusOn(was)
  }
  /** Back closes an open menu before it leads anywhere. Returns what takes it off the list. */
  const addMenu = (close: () => void) => {
    setMenus((all) => [...all, close])
    return () => void setMenus((all) => all.filter((it) => it !== close))
  }

  const open = createMemo<Open>(() => ({
    menu: menus().length > 0,
    find: findOpen(),
    question: question() !== null,
    panel: chosen() !== null,
    sub: sub() !== null,
    page: stage() !== "gate" && page() !== "network",
  }))
  const step = (next: ReturnType<typeof backStep>) => {
    switch (next) {
      case "menu":
        return menus().at(-1)?.()
      case "find":
        return void setFindOpen(false)
      case "question":
        return cancelQuestion()
      case "panel":
        return closePanel()
      case "sub":
        return closeSub()
      case "page":
        return go("network")
    }
  }
  const back = () => step(backStep(open()))
  /**
   * Escape closes, but never changes the page. Menus and Find hear it themselves. `first` is
   * what was in front when the key went down: a menu has closed by now, and that was all.
   */
  const escape = (first: ReturnType<typeof backStep>) => {
    if (first === "question" || first === "panel") step(backStep(open()))
  }

  // While a handler is registered, Android no longer leaves the app on Back.
  if (onWeb) createBrowserBack(() => backSteps(open()), back)
  else if (/Android/.test(navigator.userAgent)) {
    createEffect(
      () => backStep(open()) !== null,
      (needed) => {
        if (!needed) return
        const listener = onBackButtonPress(back)
        return () => void listener.then((it) => it.unregister())
      },
    )
  }

  // The connection

  let stageBefore = stage()
  let pastBefore = past()
  const stateChanged = (from: Element | null) => {
    const { state } = view()
    if (state !== "connecting") setSigningIn(false)
    setReading(false)
    // Not on every change: a refresh comes and goes while somebody reads the question.
    if (past() !== pastBefore) setQuestion(null)
    pastBefore = past()
    if (state === "signed-out") devices.startAgain()
    flush()
    // Without a menu, each state is a page of its own. The question belonged to the one before.
    if (stage() === "gate" && question()) {
      setQuestion(null)
      flush()
    }
    if (stage() !== stageBefore) {
      setSub(null)
      closeAll()
      flush()
    }
    stageBefore = stage()
    moveFocusOn(from)
  }
  /** After a change of state: to what needs an answer now, or off a control that is gone. */
  const moveFocusOn = (from: Element | null) => {
    const first = document.querySelector<HTMLElement>("[data-focus-first]")
    if (first && (from === document.body || !from?.isConnected || content()?.contains(from))) first.focus()
    else if (from && !from.isConnected) title()?.focus({ preventScroll: true })
  }
  /** From the sign-in page, which stays until the answer is there. */
  const connect = async (password: string | null) => {
    setSigningIn(true)
    // A refused command changes no state.
    if (!(await session.connect(password))) setSigningIn(false)
  }
  const forgetLogin = async () => {
    await session.forgetLogin()
    if (!session.problem()) devices.startAgain()
  }
  /** "See the last reading" and the way back to the page that wants an answer. */
  const showReading = (is: boolean) => {
    const from = document.activeElement
    setReading(is)
    go("network")
    stageBefore = stage()
    moveFocusOn(from)
  }

  // The pages

  const network = createNetwork(snapshot, session.refreshed)
  const devices = createDevices(snapshot, session.refreshed)
  const settingsPage = createSettingsPage(() => go("settings"))
  const layout = createMemo(() => {
    const now = { width: width(), phone: phone(), decos: snapshot().units.length, accessPoint: isAccessPoint(snapshot()) }
    return { form: flowForm(now), over: panelOver({ ...now, network: page() === "network" }) }
  })
  /** Opens a device or a Deco on Network, with the focus on its row. */
  const reveal = (choice: Exclude<Choice, { kind: "connection" }>) => {
    go("network")
    if (choice.kind === "device") network.reveal(choice.key)
    choose(choice)
    const row = [...document.querySelectorAll<HTMLElement>(`main [data-opener="${CSS.escape(openerOf(choice))}"]`)]
    row[0]?.scrollIntoView({ block: "nearest" })
    if (!phone()) row[0]?.focus({ preventScroll: true })
  }
  /** The log is a section of Settings. Without a menu it is a page. */
  const showLog = (opener: string) => (stage() === "gate" ? openSub({ kind: "log" }, opener) : settingsPage.goTo("log"))

  return {
    ...session,
    connect,
    forgetLogin,
    width,
    phone,
    stage,
    past,
    showReading,
    page,
    sub,
    go,
    choosePage,
    openSub,
    closeSub,
    chosen,
    choose,
    closePanel,
    panelOver: () => layout().over,
    /** "columns" or "tree". */
    flowForm: () => layout().form,
    question,
    ask,
    cancelQuestion,
    findOpen,
    setFindOpen,
    addMenu,
    back,
    inFront: () => backStep(open()),
    escape,
    reveal,
    showLog,
    network,
    devices,
    settingsPage,
  }
}

export type Deco = ReturnType<typeof createDeco>

export const DecoContext = createContext<Deco>()
export const useDeco = () => useContext(DecoContext)
