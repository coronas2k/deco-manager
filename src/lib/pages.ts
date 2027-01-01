import type { ConnectionState } from "~/lib/connection"

/** In the order of the menu and of Ctrl+1 to Ctrl+4. No more than four: a phone has no room for a fifth. */
export const PAGES = [
  { id: "network", label: "Network" },
  { id: "devices", label: "Devices" },
  { id: "settings", label: "Settings" },
  { id: "messages", label: "Messages" },
] as const
export type PageId = (typeof PAGES)[number]["id"]

/** `gate` is a page without a menu: sign-in, and every state that has nothing to show or needs an answer. */
export type Stage = "pages" | "placeholders" | "gate"

/** Which page a state shows: docs/specifications/ui/03-layout-and-navigation.md. */
export function stageFor(now: {
  state: ConnectionState
  hasData: boolean
  /** The app knows whether there is a saved login. */
  started: boolean
  /** The user pressed "See the last reading". */
  reading: boolean
  /** The user pressed Connect on the sign-in page. */
  signingIn: boolean
}): Stage {
  switch (now.state) {
    case "connected":
    case "refreshing":
      return now.hasData ? "pages" : "placeholders"
    case "connecting":
      return now.signingIn ? "gate" : now.hasData ? "pages" : "placeholders"
    case "locked":
    case "host_key_changed":
      return now.hasData && now.reading ? "pages" : "gate"
    case "signed-out":
      return now.started ? "gate" : "placeholders"
    case "unsupported":
      return "gate"
    default:
      return now.hasData ? "pages" : "gate"
  }
}

/** What is open, from the one that Back and Escape close first. */
export type Open = {
  /** A menu or a list. */
  menu: boolean
  find: boolean
  question: boolean
  panel: boolean
  /** About Deco, a list page, or the log without a menu. */
  sub: boolean
  /** A page of the menu other than Network. */
  page: boolean
}
const ORDER = ["menu", "find", "question", "panel", "sub", "page"] as const
export type BackStep = (typeof ORDER)[number]

/** The next step of Back. Null when it should leave the app. */
export const backStep = (open: Open): BackStep | null => ORDER.find((step) => open[step]) ?? null

/** How often Back can be pressed before it leaves the app. */
export const backSteps = (open: Open): number => ORDER.filter((step) => open[step]).length
