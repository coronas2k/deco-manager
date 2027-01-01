import { createContext, createEffect, createMemo, createSignal, createStore, flush, onSettled, useContext } from "solid-js"
import { type Band, callsIn, type Client, createHome, createSections, type Section, type Setting, type Size, type Unit } from "~/data"
import { at, clock, rate } from "~/lib/format"

export const ADDRESS = "192.168.68.1"
export const EMAIL = "name@example.com"

export type State =
  | "fine" | "deco" | "down" | "ap" | "big" | "long" | "partial"
  | "out" | "connecting" | "first" | "locked" | "identity" | "unsupported"
  | "paused" | "waiting" | "unreachable" | "failed" | "old" | "server"
export type Screen = "home" | "devices" | "settings" | "messages" | "log" | "about"
export type SortKey = "name" | "unit" | "band" | "ip" | "mac" | "down" | "up"
export type FilterKey = "unit" | "kind" | "band" | "status"
/** The chosen values. None chosen means all. */
export type Filter = Record<FilterKey, string[]>
const noFilter = (): Filter => ({ unit: [], kind: [], band: [], status: [] })
export type Look = "system" | "light" | "dark"

/** What the bar at the bottom offers. */
export const STATES: [group: string, states: [State, string][]][] = [
  ["Connected", [["fine", "All fine"], ["deco", "A Deco is offline"], ["down", "Internet is down"], ["ap", "Access point mode"], ["big", "Five Decos, 61 devices"], ["long", "120 devices, 26 busy on one Deco"], ["partial", "Some values not read"]]],
  ["Sign-in", [["out", "Sign-in"], ["first", "First reading"], ["locked", "Locked"], ["identity", "Changed identity"], ["unsupported", "Unsupported Deco"]]],
  ["Not live", [["paused", "Paused"], ["waiting", "Waiting for the TP-Link Deco app"], ["unreachable", "Deco not reachable"], ["failed", "Connection failed"], ["old", "Old data"], ["server", "Server not reachable (web)"]]],
]
const KNOWN = new Set<string>([...STATES.flatMap(([, states]) => states.map(([state]) => state)), "connecting"])
const SCREENS = new Set<string>(["home", "devices", "settings", "messages", "log", "about"])

/** These can also happen before anything was read. Then the page says only that. */
export const MAYBE_EMPTY: State[] = ["paused", "waiting", "unreachable", "failed", "server", "locked", "identity"]
/** These need an answer first, so they open without the last reading. */
const GATES: State[] = ["locked", "identity"]
/** The eight busiest devices of a Deco are shown, the others fold behind a count. */
const TOP = 8
const START = at(18, 30)

const STATUS: Partial<Record<State, [tone: string, word: string]>> = {
  paused: ["warn", "Paused"],
  old: ["warn", "Out of date"],
  locked: ["bad", "Sign-in stopped"],
  out: ["idle", "Signed out"],
  connecting: ["idle", "Connecting"],
  first: ["idle", "Connecting"],
  waiting: ["warn", "Waiting"],
  unreachable: ["warn", "Not reachable"],
  failed: ["bad", "Connection failed"],
  identity: ["bad", "Not trusted"],
  unsupported: ["bad", "Not supported"],
  server: ["warn", "Server not reachable"],
}

const sizeOf = (state: State): Size => (state === "big" || state === "long" ? state : "normal")

interface Ui {
  state: State
  screen: Screen
  /** The section of Settings that is marked. */
  section: string | null
  /** The page to return to from About and the log. */
  back: Screen
  /** The Deco, the device or "conn" in the panel. */
  selected: string | null
  highlight: Band | null
  sort: SortKey
  turned: boolean
  filter: Filter
  question: string | null
  /** Whether Devices shows the offline ones, below their count. */
  offline: boolean
  saving: { key: string; word: string } | null
  done: string[]
  open: Record<string, boolean>
  find: boolean
  look: Look
  /** Whether the last reading is shown although it is not live. */
  reading: boolean
  refreshing: boolean
  autoRefresh: boolean
  saved: boolean
  address: string
  email: string
  password: string
  errors: Partial<Record<"address" | "email" | "password", string>>
  edit: boolean
  time: number
  retryIn: number
}

/** Everything the screens share. Call it once, inside the root component. */
export function createFlow() {
  const start = new URLSearchParams(location.hash.slice(1))
  const first = KNOWN.has(start.get("state") ?? "") ? (start.get("state") as State) : "fine"
  const given = start.get("screen") ?? ""
  const signedOut = first === "out"
  /** Without the bar of the mockup, and without anything that moves by itself: for pictures. */
  const bare = start.get("bare") === "true"
  const look = start.get("theme")

  const [ui, setUi] = createStore<Ui>({
    state: first,
    screen: SCREENS.has(given) ? (given as Screen) : "home",
    section: null,
    back: "home",
    selected: start.get("sel"),
    highlight: null,
    sort: "name",
    turned: false,
    filter: noFilter(),
    question: null,
    offline: false,
    saving: null,
    done: [],
    open: {},
    find: false,
    look: look === "light" || look === "dark" ? look : bare ? "light" : "system",
    reading: start.has("peek") ? start.get("peek") === "true" : !GATES.includes(first),
    refreshing: false,
    autoRefresh: true,
    saved: !signedOut,
    address: signedOut ? "" : ADDRESS,
    email: signedOut ? "" : EMAIL,
    password: "",
    errors: {},
    edit: false,
    time: START,
    retryIn: 42,
  })
  const [home, setHome] = createStore(createHome(sizeOf(first)))
  const [sections, setSections] = createStore(createSections())
  let size = sizeOf(first)

  // The window

  const measure = () => ({ width: innerWidth, height: innerHeight, page: document.documentElement.clientWidth })
  const [view, setView] = createSignal(measure())
  const dark = matchMedia("(prefers-color-scheme: dark)")
  const [systemDark, setSystemDark] = createSignal(dark.matches)
  onSettled(() => {
    const resized = () => setView(measure())
    const turned = () => setSystemDark(dark.matches)
    // The root also changes its width when a scroll bar appears.
    const watch = new ResizeObserver(resized)
    watch.observe(document.documentElement)
    addEventListener("resize", resized)
    dark.addEventListener("change", turned)
    return () => {
      watch.disconnect()
      removeEventListener("resize", resized)
      dark.removeEventListener("change", turned)
    }
  })
  const theme = createMemo(() => (ui.look === "system" ? (systemDark() ? "dark" : "light") : ui.look))
  createEffect(theme, (name) => {
    document.documentElement.className = name
  })
  document.documentElement.toggleAttribute("data-bare", bare)

  // What the state means

  const ap = () => ui.state === "ap"
  const past = () => ui.state === "old" || MAYBE_EMPTY.includes(ui.state)
  /** No menu and no data: sign-in, and every state in which nothing was read yet. */
  const gated = () => ["out", "connecting", "unsupported"].includes(ui.state) || (MAYBE_EMPTY.includes(ui.state) && !ui.reading)
  const noLog = () => ui.state === "out" && !ui.saved
  const time = () => clock(ui.time)
  const status = (): { tone: string; word: string } => {
    if (ui.refreshing) return { tone: "ok", word: "Refreshing" }
    const [tone, word] = STATUS[ui.state] ?? ["ok", "Connected"]
    return { tone, word }
  }
  const calls = createMemo(() => (noLog() ? [] : callsIn(ui.state)))

  // The home

  const unit = (id: string | null) => home.units.find((it) => it.id === id)
  const unitOn = (it: Unit) => !(ui.state === "deco" && it.id === "loft")
  const isOn = (it: Client) => !it.off && unitOn(unit(it.unit)!)
  const flows = (it: Client) => isOn(it) && ui.state !== "down"
  const down = (it: Client) => (flows(it) ? it.down : 0)
  const up = (it: Client) => (flows(it) ? it.up : 0)
  const clientsOf = (id: string) => home.clients.filter((it) => it.unit === id)
  const behind = (id: string) => home.units.filter((it) => it.parent === id)
  const total = (id: string, of: (it: Client) => number): number =>
    clientsOf(id).reduce((sum, it) => sum + of(it), 0) + behind(id).reduce((sum, it) => sum + total(it.id, of), 0)
  const online = createMemo(() => home.clients.filter(isOn))
  const unitsOnline = () => home.units.filter(unitOn).length
  const busiest = createMemo(() => Math.max(...home.clients.map(down), 1))
  /** The rows of one Deco: the busiest ones, and what stays behind the count. */
  const rowsOf = (id: string) => {
    const all = clientsOf(id)
    const busy = all.filter(down).sort((a, b) => down(b) - down(a))
    const still = all.filter((it) => !down(it)).sort((a, b) => Number(isOn(b)) - Number(isOn(a)))
    return { busy: busy.slice(0, TOP), rest: [...busy.slice(TOP), ...still] }
  }
  const folded = (rest: Client[]) => {
    const active = rest.filter(down).length
    const offline = rest.filter((it) => !isOn(it)).length
    const idle = rest.length - active - offline
    return [active && `${active} more active`, idle && `${idle} idle`, offline && `${offline} offline`].filter(Boolean).join(", ")
  }
  const rateOf = (it: Client) => (isOn(it) ? rate(down(it)) : "Offline")

  // What only a router has is left out in access point mode, and named in the last section.
  const shownSections = createMemo((): Section[] => {
    if (!ap()) return sections
    return sections.map((it) => {
      if (it.id === "internet") {
        return { ...it, title: "WAN port", rows: [{ label: "Status", value: "Online" }, ...it.rows.filter((row) => row.label === "Last speed test")] }
      }
      if (it.id === "local") {
        return { ...it, title: "Access point", rows: [{ label: "Mode", value: "Access point" }, { label: "Deco address", value: ADDRESS }] }
      }
      return it.id === "security" ? { ...it, rows: it.rows.filter((row) => row.label === "Blocked devices") } : it
    })
  })
  const index = (): [id: string, title: string][] => [
    ...shownSections().map((it): [string, string] => [it.id, it.title]),
    ...(ap() ? [["router", "Done by your router"] as [string, string]] : []),
    ["this-app", "This app"],
    ["log", "Log"],
  ]

  // Moving between pages

  const query = () => {
    const now = new URLSearchParams()
    if (bare) now.set("bare", "true")
    if (ui.state !== "fine") now.set("state", ui.state)
    if (ui.screen !== "home") now.set("screen", ui.screen)
    return `#${now}`
  }
  /** Follows the state. A new page gets its own step, so that the Back button of the browser works. */
  const remember = (step: boolean) => {
    flush()
    if (query() !== (location.hash || "#")) history[step ? "pushState" : "replaceState"](null, "", query())
  }
  const show = (screen: Screen, section: string | null = null) => {
    setUi((d) => {
      if (screen === "log" || screen === "about") d.back = d.screen === "log" || d.screen === "about" ? d.back : d.screen
      d.screen = screen
      d.section = section
      d.selected = null
      d.question = null
      d.find = false
    })
    remember(true)
    if (section) toSection(section)
    else scrollTo(0, 0)
  }
  /** Until then, scrolling does not change the mark in the list of sections. */
  let holdUntil = 0
  const toSection = (id: string) => {
    holdUntil = Date.now() + 400
    document.getElementById(id)?.scrollIntoView({ block: "start" })
  }
  const goToSection = (id: string) => {
    show("settings", id)
    document.querySelector<HTMLElement>(`#${id} h2`)?.focus({ preventScroll: true })
  }
  /** The log is a section of Settings. Without a menu there are no Settings, so then it is a page. */
  const showLog = () => (gated() ? show("log") : goToSection("log"))
  const followScroll = () => {
    if (ui.screen !== "settings" || Date.now() < holdUntil) return
    const all = index().map(([id]) => id)
    const passed = all.filter((id) => (document.getElementById(id)?.getBoundingClientRect().top ?? Infinity) < 160)
    const end = scrollY > 0 && innerHeight + scrollY >= document.documentElement.scrollHeight - 2
    setUi((d) => {
      d.section = end ? all.at(-1)! : (passed.at(-1) ?? all[0])
    })
  }

  // The panel

  let opener: Element | null = null
  const select = (id: string) => {
    const closes = ui.selected === id
    if (!closes) opener = document.activeElement
    setUi((d) => {
      d.selected = closes ? null : id
      d.question = null
    })
  }
  const closePanel = () => {
    setUi((d) => {
      d.selected = null
      d.question = null
    })
    flush()
    if (opener instanceof HTMLElement && opener.isConnected) opener.focus({ preventScroll: true })
  }
  /** From Find: opens what was found on Network, also if it is behind a count. */
  const reveal = (id: string) => {
    const client = home.clients.find((it) => it.id === id)
    const hidden = client && rowsOf(client.unit).rest.some((it) => it.id === id)
    show("home")
    setUi((d) => {
      d.selected = id
      if (hidden) d.open[client.unit] = d.open[`t${client.unit}`] = true
    })
    flush()
    const row = document.querySelector<HTMLElement>(`[data-id="${id}"]`)
    row?.scrollIntoView({ block: "nearest" })
    row?.focus({ preventScroll: true })
    opener = row
  }

  // The filters of Devices. They stay while the user looks at another page.

  const clearFilter = () =>
    setUi((d) => {
      d.filter = noFilter()
    })
  const toggleFilter = (key: FilterKey, value: string) =>
    setUi((d) => {
      const at = d.filter[key].indexOf(value)
      if (at < 0) d.filter[key].push(value)
      else d.filter[key].splice(at, 1)
    })
  const traits = (it: Client): Record<FilterKey, string> => ({
    unit: it.unit,
    kind: it.kind,
    band: it.band,
    status: !isOn(it) ? "offline" : down(it) || up(it) ? "active" : "idle",
  })
  /** `except` leaves one filter out: for counting what its other values would show. */
  const fits = (it: Client, except?: FilterKey) => {
    const has = traits(it)
    return (Object.keys(has) as FilterKey[]).every((key) => key === except || !ui.filter[key].length || ui.filter[key].includes(has[key]))
  }

  // Connection. Every pause here plays the time that the router would need.

  const enter = (state: State, change: Partial<Ui> = {}) => {
    // Another home or another account has other Decos.
    if (state === "out" || sizeOf(state) !== size) clearFilter()
    if (sizeOf(state) !== size) {
      size = sizeOf(state)
      const next = createHome(size)
      setHome((d) => {
        d.units = next.units
        d.clients = next.clients
      })
    }
    setUi((d) => {
      Object.assign(d, { state, retryIn: 42, selected: null, question: null, find: false, errors: {}, password: "", edit: false, refreshing: false, open: {} }, change)
    })
    remember(false)
  }
  /** From the bar of the mockup. */
  const pick = (state: State) => {
    const out = state === "out"
    enter(state, { screen: "home", section: null, reading: !GATES.includes(state), saved: !out, address: out ? "" : ADDRESS, email: out ? "" : EMAIL, time: START })
    scrollTo(0, 0)
  }
  const read = (next: number) => {
    setHome((d) => {
      for (const it of d.clients) {
        if (!it.base[0]) continue
        it.down = it.base[0] * (0.55 + Math.random() * 0.8)
        it.up = it.base[1] * (0.55 + Math.random() * 0.8)
      }
    })
    setUi((d) => {
      d.time = next
      d.refreshing = false
    })
  }
  const refresh = () => {
    if (ui.refreshing) return
    const next = ui.time + 30
    setUi((d) => {
      d.refreshing = true
    })
    setTimeout(() => ui.refreshing && read(next), 700)
  }
  /** Back to live data after a pause or a loss. */
  const renew = () => {
    enter("fine", { refreshing: true })
    setTimeout(() => ui.refreshing && read(at(18, 42, 10)), 1100)
  }
  const signIn = () => {
    enter("connecting", { screen: "home" })
    setTimeout(() => ui.state === "connecting" && enter("first", { saved: true, time: at(18, 42, 10) }), 1200)
    setTimeout(() => ui.state === "first" && enter("fine"), 2400)
  }
  const submit = () => {
    if (ui.state === "connecting") return
    const errors: Ui["errors"] = {}
    if (!ui.address.trim()) errors.address = "Enter the Deco address."
    if (!ui.email.trim()) errors.email = "Enter the account email."
    if (!ui.password && !(ui.saved && ["out", "failed"].includes(ui.state))) errors.password = "Enter the account password."
    const wrong = Object.keys(errors)[0]
    if (!wrong) return signIn()
    setUi((d) => {
      d.errors = errors
    })
    flush()
    document.getElementById(wrong)?.focus()
  }
  const retry = () => (ui.reading ? renew() : signIn())
  const pause = () => enter("paused")
  /** In the locked form: another address or email. */
  const edit = () => {
    setUi((d) => {
      d.edit = true
    })
    flush()
  }
  const leave = () => enter("out", { saved: true, address: ADDRESS, email: EMAIL, screen: "home" })
  const forget = () => enter("out", { saved: false, address: "", email: "", screen: "home" })
  const trust = () => enter("out", { saved: true, address: ADDRESS, email: EMAIL, screen: "home" })
  const elsewhere = () => {
    enter("out", { saved: false, address: "", email: EMAIL, screen: "home" })
    flush()
    document.getElementById("address")?.focus()
  }
  const showReading = (reading: boolean) => enter(ui.state, { reading, screen: "home" })

  // Changes: one press, one change, then read back. What is shown is always what the Deco reported.

  const change = (setting: Setting, sure = false) => {
    if (!setting.key || ui.saving) return
    const { key, ask } = setting
    if (ask && !sure) return askFor(key)
    setUi((d) => {
      d.question = null
      d.saving = { key, word: "Sending…" }
    })
    setTimeout(() => setUi((d) => {
      if (d.saving) d.saving.word = "Checking…"
    }), 800)
    setTimeout(() => {
      setSections((d) => {
        for (const row of d.flatMap((it) => it.rows)) if (row.key === key) row.on = !row.on
      })
      setUi((d) => {
        d.saving = null
        d.done.push(key)
      })
    }, 1700)
  }
  let asker: Element | null = null
  const askFor = (question: string) => {
    asker = document.activeElement
    setUi((d) => {
      d.question = question
    })
  }
  const cancelQuestion = () => {
    setUi((d) => {
      d.question = null
    })
    flush()
    if (asker instanceof HTMLElement && asker.isConnected) asker.focus()
  }

  // Keys, the Back button and the clock

  onSettled(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !event.defaultPrevented && !ui.find) {
        if (ui.question) cancelQuestion()
        else if (ui.selected) closePanel()
      }
      if (["f", "k"].includes(event.key.toLowerCase()) && (event.ctrlKey || event.metaKey) && !event.altKey && !gated()) {
        event.preventDefault()
        setUi((d) => {
          d.find = true
        })
      }
    }
    const onBack = () => {
      const now = new URLSearchParams(location.hash.slice(1))
      const screen = now.get("screen") ?? "home"
      setUi((d) => {
        d.screen = SCREENS.has(screen) ? (screen as Screen) : "home"
        d.selected = null
        d.section = null
      })
    }
    const timer = setInterval(() => {
      if (bare) return
      if (ui.state !== "waiting") return
      if (ui.retryIn <= 0) return retry()
      setUi((d) => {
        d.retryIn -= 1
      })
    }, 1000)
    const auto = setInterval(() => {
      if (!bare && ui.autoRefresh && !past() && !gated() && ui.state !== "first" && !document.hidden) refresh()
    }, 30_000)
    addEventListener("keydown", onKey)
    addEventListener("popstate", onBack)
    addEventListener("scroll", followScroll, { passive: true })
    return () => {
      clearInterval(timer)
      clearInterval(auto)
      removeEventListener("keydown", onKey)
      removeEventListener("popstate", onBack)
      removeEventListener("scroll", followScroll)
    }
  })

  return {
    ui, setUi, home, view, bare, theme,
    ap, past, gated, noLog, time, status, calls,
    unit, unitOn, isOn, down, up, total, clientsOf, behind, online, unitsOnline, busiest, rowsOf, folded, rateOf,
    shownSections, index,
    show, goToSection, showLog, select, closePanel, reveal,
    enter, pick, refresh, renew, signInAgain: signIn, submit, edit, retry, pause, leave, forget, trust, elsewhere, showReading,
    clearFilter, toggleFilter, traits, fits,
    change, askFor, cancelQuestion,
  }
}

export type Flow = ReturnType<typeof createFlow>
export const FlowContext = createContext<Flow>()
export const useFlow = () => useContext(FlowContext)
