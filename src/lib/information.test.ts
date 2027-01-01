import { expect, it } from "vitest"
import type { UiMessage } from "~/bindings/UiMessage"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { emptySnapshot } from "./empty-snapshot"
import {
  latencyLabel,
  messageTitle,
  profileCaption,
  ruleLabel,
  speedTestState,
} from "./information"

it("tells a speed test from none and from no answer", () => {
  const state = (changes: Partial<UiSnapshot>) => speedTestState({ ...emptySnapshot(), ...changes })
  expect(state({})).toBe("unknown")
  expect(state({ speedtest_label: "no result" })).toBe("none")
  expect(state({ speedtest_label: "no result", speed_down: 0, speed_up: 0 })).toBe("none")
  expect(state({ speedtest_label: "≥ 50 Mbps", speed_down: 942_000, speed_up: 0 })).toBe("done")
})

it("rounds the latency and leaves out an empty one", () => {
  expect(latencyLabel(11.6)).toBe("12 ms")
  expect(latencyLabel(0)).toBe("")
  expect(latencyLabel(null)).toBe("")
})

it("does not guess whether a rule is on", () => {
  expect([true, false, null].map(ruleLabel)).toEqual(["Enabled", "Disabled", ""])
})

it("lists only the parts of a parental profile that apply", () => {
  const none = {
    name: "Kids",
    internet_blocked: false,
    client_count: 0,
    filter_level: "",
    time_limits_enabled: false,
    bed_time_enabled: false,
    off_time_enabled: false,
  }
  expect(profileCaption(none)).toBe("")
  expect(profileCaption({ ...none, client_count: 1, bed_time_enabled: true })).toBe("1 device · Bedtime")
  expect(
    profileCaption({
      ...none,
      client_count: 2,
      filter_level: "teen",
      time_limits_enabled: true,
      bed_time_enabled: true,
      off_time_enabled: true,
    }),
  ).toBe("2 devices · Filter: teen · Time limits, Bedtime, Off time")
})

it("puts internal message names into words", () => {
  const title = (text: string) => messageTitle({ title: text } as UiMessage)
  expect(title("new_client")).toBe("New device joined")
  expect(title("firmware_upgrade")).toBe("Firmware update available")
  expect(title("wps_2_enabled")).toBe("Wps 2 enabled")
  expect(title("Port scan on eth_0")).toBe("Port scan on eth_0")
  expect(title(" ")).toBe("Message")
})
