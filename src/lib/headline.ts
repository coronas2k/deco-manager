import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { Tone } from "~/lib/connection"
import { decoName, type Home } from "~/lib/flow"
import { isAccessPoint } from "~/lib/mode"

// The answer at the top of Network: docs/specifications/ui/05-screens.md, "Headline" and "Sentence below".

type Look = {
  /** The data is not live. */
  past: boolean
  /** When it was read. */
  time: string
}

const count = (n: number, word: string) => `${n} ${n === 1 ? word : `${word}s`}`

export function headline(snap: UiSnapshot, { decos }: Home, look: Look): { tone: Tone; text: string } {
  const known = snap.internet === "online" || snap.internet === "offline"
  if (look.past && known) return { tone: "idle", text: `Internet was ${snap.internet} at ${look.time}` }
  if (snap.internet === "offline") return { tone: "destructive", text: "The internet is down" }
  if (!known) return { tone: "idle", text: "Internet status not reported" }
  if (!snap.units_reported) return { tone: "ok", text: "The internet is online" }
  const offline = decos.filter((it) => !it.unit.online)
  if (offline.length === 0) return { tone: "ok", text: "Everything is online" }
  const who = offline.length === 1 ? `${decoName(offline[0].unit)} is` : `${offline.length} Decos are`
  return { tone: "warn", text: `${who} offline` }
}

export function sentence(snap: UiSnapshot, home: Home, look: Look): string {
  const offline = home.decos.filter((it) => !it.unit.online)
  const online = home.clients.filter((it) => it.online).length
  const decos = snap.units_reported && count(home.decos.length - offline.length, "Deco")
  const devices = snap.clients_reported && `${online} of ${count(home.clients.length, "device")}`

  // What was is said first: nothing below may speak of now.
  if (look.past) {
    const known = [decos, devices].filter(Boolean)
    const alone = known.length === 1 && known[0] === "1 Deco"
    return [
      known.length > 0 && `${known.join(" and ")} ${alone ? "was" : "were"} online.`,
      !decos && "Decos not reported.",
      !devices && "Devices not reported.",
    ]
      .filter(Boolean)
      .join(" ")
  }
  const main = home.decos[0]
  if (main && snap.internet === "offline") {
    const name = decoName(main.unit)
    if (offline.length === 0) return `The Decos work, but ${name} has no connection to the internet.`
    return `${name} has no connection to the internet, and ${count(offline.length, "Deco")} ${offline.length === 1 ? "is" : "are"} offline.`
  }
  if (offline.length > 0) {
    const where = offline.length === 1 ? decoName(offline[0].unit) : "these Decos"
    const lost = `The devices on ${where} have no connection.`
    return snap.internet === "online" ? `The internet works. ${lost}` : lost
  }
  const counts = `${decos || "Decos not reported"}, ${devices || "devices not reported"}`
  return isAccessPoint(snap) ? `${counts}. The Decos work as access points.` : counts
}
