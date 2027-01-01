import type { Setting } from "~/bindings/Setting"

export const SETTING_NAMES: Record<Setting, string> = {
  night_mode: "Night mode for the lights",
  fast_roaming: "Fast roaming",
  beamforming: "Beamforming",
  client_isolation: "Client isolation",
  upnp: "UPnP",
  sip_alg: "SIP helper",
}
