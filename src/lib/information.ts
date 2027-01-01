import type { UiMessage } from "~/bindings/UiMessage"
import type { UiParentalProfile } from "~/bindings/UiParentalProfile"
import type { UiSnapshot } from "~/bindings/UiSnapshot"

const joined = (parts: (string | false)[]) => parts.filter((part) => part && part.trim()).join(" · ")

/** "none" is an answer from the Deco. "unknown" means that it did not answer. */
export function speedTestState(snap: UiSnapshot): "done" | "none" | "unknown" {
  if (snap.speedtest_label === "no result") return "none"
  return snap.speed_down === null && snap.speed_up === null ? "unknown" : "done"
}

/** Empty when the test has no latency. */
export function latencyLabel(ms: number | null): string {
  const whole = Math.round(ms ?? 0)
  return whole > 0 ? `${whole} ms` : ""
}

/** The on or off of a rule. Empty when the router did not say. */
export function ruleLabel(enabled: boolean | null): string {
  return enabled === null ? "" : enabled ? "Enabled" : "Disabled"
}

export function profileCaption(profile: UiParentalProfile): string {
  const devices = profile.client_count
  const limits = [
    profile.time_limits_enabled && "Time limits",
    profile.bed_time_enabled && "Bedtime",
    profile.off_time_enabled && "Off time",
  ]
  return joined([
    devices > 0 && `${devices} ${devices === 1 ? "device" : "devices"}`,
    profile.filter_level.trim() && `Filter: ${profile.filter_level}`,
    limits.filter(Boolean).join(", "),
  ])
}

/** Some messages have an internal name in place of a title. */
export function messageTitle(message: UiMessage): string {
  const title = message.title.trim()
  if (title === "") return "Message"
  if (title === "new_client") return "New device joined"
  if (title === "firmware_upgrade") return "Firmware update available"
  if (!/^[a-z0-9_]+$/.test(title)) return title
  const words = title.replace(/_/g, " ").trim()
  return words.charAt(0).toUpperCase() + words.slice(1)
}
