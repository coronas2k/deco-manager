import type { Setting } from "~/bindings/Setting"

type About = {
  /** What the row calls it, for notes on other rows. */
  label: string
  /** What the switch turns on. */
  name: string
  /** Asked before the change goes out. Only where it interrupts Wi-Fi. */
  warning?: string
  /** An access point does not have it. */
  routerOnly?: boolean
}

const WIFI_DROPS =
  "Wi-Fi drops for a short time for every wireless device, also for this one if it uses Wi-Fi. They connect again by themselves."

/** The router settings with a switch: the on/off changes that rule 1 of CLAUDE.md lists. */
export const SETTINGS: Record<Setting, About> = {
  night_mode: { label: "Unit LEDs", name: "Night mode of the unit LEDs" },
  fast_roaming: { label: "Fast Roaming (802.11r)", name: "Fast Roaming", warning: WIFI_DROPS },
  beamforming: { label: "Beamforming", name: "Beamforming", warning: WIFI_DROPS },
  client_isolation: { label: "Client Isolation", name: "Client Isolation", routerOnly: true },
  upnp: { label: "UPnP", name: "UPnP", routerOnly: true },
  sip_alg: { label: "SIP ALG", name: "SIP ALG", routerOnly: true },
}
