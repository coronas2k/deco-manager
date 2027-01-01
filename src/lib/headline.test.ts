import { expect, it } from "vitest"
import type { UiClient } from "~/bindings/UiClient"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { emptySnapshot } from "./empty-snapshot"
import { readHome } from "./flow"
import { headline, sentence } from "./headline"

const unit = (nickname: string, online = true) =>
  ({ mac: nickname, nickname, online, main: nickname === "Hall", parent_mac: "Hall", signal: "", down_kbps: 1, up_kbps: 1 }) as UiUnit
const client = (mac: string, online: boolean) => ({ mac, online, unit_mac: "Hall", down_kbps: 0, up_kbps: 0 }) as UiClient
const clients = [client("x", true), client("y", true), client("z", false)]

function say(changes: Partial<UiSnapshot>, past = false): [string, string, string] {
  const snap = { ...emptySnapshot(), internet: "online", units: [unit("Hall"), unit("Loft")], clients, units_reported: true, clients_reported: true, ...changes }
  const look = { past, time: "18:30:00" }
  const home = readHome(snap)
  const { tone, text } = headline(snap, home, look)
  return [tone, text, sentence(snap, home, look)]
}
const oneOff = [unit("Hall"), unit("Loft", false)]
const twoOff = [...oneOff, unit("Study", false)]

it.each<[string, Partial<UiSnapshot>, string, string, string]>([
  ["all fine", {}, "ok", "Everything is online", "2 Decos, 2 of 3 devices"],
  ["one Deco", { units: [unit("Hall")] }, "ok", "Everything is online", "1 Deco, 2 of 3 devices"],
  ["an access point", { mode: "AP" }, "ok", "Everything is online", "2 Decos, 2 of 3 devices. The Decos work as access points."],
  ["a Deco offline", { units: oneOff }, "warn", "Loft is offline", "The internet works. The devices on Loft have no connection."],
  ["two offline", { units: twoOff }, "warn", "2 Decos are offline", "The internet works. The devices on these Decos have no connection."],
  ["internet down", { internet: "offline" }, "destructive", "The internet is down", "The Decos work, but Hall has no connection to the internet."],
  ["down, and a Deco offline", { internet: "offline", units: oneOff }, "destructive", "The internet is down", "Hall has no connection to the internet, and 1 Deco is offline."],
  ["down, and two offline", { internet: "offline", units: twoOff }, "destructive", "The internet is down", "Hall has no connection to the internet, and 2 Decos are offline."],
  ["internet unknown", { internet: "unreported", units: oneOff }, "idle", "Internet status not reported", "The devices on Loft have no connection."],
  ["no Decos read", { units_reported: false }, "ok", "The internet is online", "Decos not reported, 2 of 3 devices"],
  ["no devices read", { clients_reported: false }, "ok", "Everything is online", "2 Decos, devices not reported"],
])("%s", (_, changes, ...answer) => {
  expect(say(changes)).toEqual(answer)
})

it("speaks of the past when the data is not live", () => {
  expect(say({}, true)).toEqual(["idle", "Internet was online at 18:30:00", "2 Decos and 2 of 3 devices were online."])
  expect(say({ internet: "offline", units: oneOff }, true)).toEqual(["idle", "Internet was offline at 18:30:00", "1 Deco and 2 of 3 devices were online."])
  expect(say({ internet: "unreported", clients_reported: false }, true)).toEqual(["idle", "Internet status not reported", "2 Decos were online. Devices not reported."])
})
