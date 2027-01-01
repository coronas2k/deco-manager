import type { Setting } from "~/bindings/Setting"

type About = {
  label: string
  /** Asked before the change goes out. Only where it interrupts Wi-Fi. */
  warning?: string
  /** An access point does not have it. */
  routerOnly?: boolean
}

const WIFI_DROPS =
  "Wi-Fi drops for a short time for every wireless device, also for this one if it uses Wi-Fi. They connect again by themselves."

/** The router settings with a switch: the on/off changes that rule 1 of CLAUDE.md lists. */
export const SETTINGS: Record<Setting, About> = {
  night_mode: { label: "Night mode for the lights" },
  fast_roaming: { label: "Fast roaming", warning: WIFI_DROPS },
  beamforming: { label: "Beamforming", warning: WIFI_DROPS },
  client_isolation: { label: "Client isolation", routerOnly: true },
  upnp: { label: "UPnP", routerOnly: true },
  sip_alg: { label: "SIP helper", routerOnly: true },
}
