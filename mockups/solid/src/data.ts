/** The demo home of the mockup. Nothing here comes from a router. */

export type Band = "w" | "6" | "5" | "2"

export interface Unit {
  id: string
  name: string
  model: string
  ip: string
  mac: string
  /** The Deco it hangs on. The main Deco has none. */
  parent: string | null
  firmware: string
  /** A firmware that is ready. */
  next?: string
  cpu?: number
  ram?: number
  signal: [band: string, level: number][]
}

export interface Client {
  id: string
  name: string
  icon: string
  kind: string
  unit: string
  band: Band
  /** kbps */
  down: number
  up: number
  /** Around what the speeds move when the page refreshes. */
  base: [down: number, up: number]
  ip: string
  mac: string
  off?: boolean
  paused?: boolean
  priority?: boolean
}

export interface Home {
  units: Unit[]
  clients: Client[]
}

export const BANDS: Record<Band, string> = { w: "Wired", 6: "6 GHz", 5: "5 GHz", 2: "2.4 GHz" }

const UNITS: Unit[] = [
  { id: "hall", name: "Main Hall", model: "BE63", ip: "192.168.68.1", mac: "AA-11-22-33-44-01", parent: null, firmware: "1.3.5", cpu: 14, ram: 50, signal: [] },
  { id: "kitchen", name: "Kitchen", model: "X55Pro", ip: "192.168.68.4", mac: "AA-11-22-33-44-04", parent: "hall", firmware: "1.7.5", signal: [["2.4 GHz", 3], ["5 GHz", 2]] },
  { id: "study", name: "Study", model: "X55Pro", ip: "192.168.68.2", mac: "AA-11-22-33-44-02", parent: "hall", firmware: "1.7.5", signal: [["2.4 GHz", 3], ["5 GHz", 3]] },
  { id: "loft", name: "Loft", model: "BE63", ip: "192.168.68.3", mac: "AA-11-22-33-44-03", parent: "study", firmware: "1.3.5", next: "1.3.6", signal: [["2.4 GHz", 2], ["5 GHz", 3], ["6 GHz", 2]] },
]

type Row = [name: string, icon: string, kind: string, unit: string, band: Band, down: number, up: number, more?: Partial<Client>]

const CLIENTS: Row[] = [
  ["Living room TV", "tv", "TV", "hall", "w", 24600, 310],
  ["Workstation", "monitor", "Computer", "hall", "w", 6400, 950],
  ["Storage server", "server", "Computer", "hall", "w", 1200, 3800],
  ["Doorbell", "video", "Camera", "hall", "2", 120, 1400],
  ["Thermostat", "thermometer", "Smart home", "hall", "2", 0, 0],
  ["Game console", "gamepad", "Game console", "hall", "5", 0, 0],
  ["Kitchen display", "tablet", "Tablet", "kitchen", "5", 3100, 140],
  ["Kitchen speaker", "speaker", "Speaker", "kitchen", "2", 320, 12],
  ["Dishwasher", "plug", "Smart home", "kitchen", "2", 0, 0],
  ["Fridge", "refrigerator", "Smart home", "kitchen", "2", 0, 0, { off: true }],
  ["Studio tablet", "tablet", "Tablet", "study", "5", 18500, 2100, { priority: true }],
  ["Work laptop", "laptop", "Computer", "study", "5", 11800, 1900],
  ["Hall phone", "smartphone", "Phone", "study", "5", 640, 88],
  ["Printer", "printer", "Printer", "study", "2", 0, 0],
  ["Desk lamp", "lamp", "Smart home", "study", "2", 0, 0],
  ["Loft TV", "tv", "TV", "loft", "5", 12000, 260],
  ["Loft laptop", "laptop", "Computer", "loft", "6", 8900, 720],
  ["New phone", "smartphone", "Phone", "loft", "6", 45, 9],
  ["Smart plug", "plug", "Smart home", "loft", "2", 0, 0, { paused: true }],
  ["Robot vacuum", "bot", "Smart home", "loft", "2", 0, 0],
  ["Old phone", "smartphone", "Phone", "loft", "5", 0, 0, { off: true }],
]

export type Size = "normal" | "big" | "long"

/** A new copy each time, because refreshing changes the speeds in it. */
export function createHome(size: Size): Home {
  const units = UNITS.map((unit) => ({ ...unit }))
  const clients = CLIENTS.map(
    ([name, icon, kind, unit, band, down, up, more], i): Client => ({
      id: `c${i}`,
      name,
      icon,
      kind,
      unit,
      band,
      down,
      up,
      base: [down, up],
      ip: `192.168.68.${50 + i * 3}`,
      mac: `AA-BB-CC-DD-EE-${(16 + i).toString(16).toUpperCase()}`,
      ...more,
    }),
  )
  const kindOf: Record<string, string> = { smartphone: "Phone", laptop: "Computer", video: "Camera", speaker: "Speaker", tv: "TV" }
  const add = (name: string, unit: string, band: Band, down: number, up: number, icon: string) => {
    const n = clients.length
    clients.push({
      id: `c${n}`,
      name,
      icon,
      kind: kindOf[icon] ?? "Smart home",
      unit,
      band,
      down,
      up,
      base: [down, up],
      ip: `192.168.68.${110 + n}`,
      mac: `AA-BB-CC-DD-FF-${n.toString(16).toUpperCase().padStart(2, "0")}`,
    })
  }
  const others = ["kitchen", "study", "loft"]
  if (size === "long") {
    const kinds = [["Phone", "smartphone"], ["Laptop", "laptop"], ["Camera", "video"], ["Speaker", "speaker"], ["Sensor", "thermometer"], ["Plug", "plug"]]
    for (let i = 0; i < 99; i++) {
      const unit = i < 34 ? "hall" : others[i % 3]
      const busy = unit === "hall" ? i < 22 : i % 4 === 0
      const [name, icon] = kinds[i % 6]
      add(`${name} ${i + 1}`, unit, (["5", "2", "6"] as const)[i % 3], busy ? 5200 / ((i % 23) + 1) : 0, busy ? 90 : 0, icon)
    }
  }
  if (size === "big") {
    units.push({ id: "garage", name: "Garage", model: "X55Pro", ip: "192.168.68.5", mac: "AA-11-22-33-44-05", parent: "hall", firmware: "1.7.5", signal: [["2.4 GHz", 2], ["5 GHz", 1]] })
    const garage = ["Garden camera", "Gate camera", "Car charger", "Pool pump", "Weather station", "Garage speaker", "Door sensor", "Water meter", "Freezer", "Workshop laptop", "Sprinkler", "Garage TV"]
    const icons: Record<number, string> = { 0: "video", 1: "video", 5: "speaker", 9: "laptop", 11: "tv" }
    garage.forEach((name, i) => add(name, "garage", i % 3 ? "2" : "5", [900, 640, 120, 30, 12][i] ?? 0, i < 5 ? 80 : 0, icons[i] ?? "plug"))
    for (let i = 0; i < 28; i++) add(`Bulb ${i + 1}`, ["hall", ...others][i % 4], "2", i % 5 ? 0 : 4, i % 5 ? 0 : 1, "lamp")
  }
  return { units, clients }
}

/** What a row of Settings shows: a fact, or a switch that the app may send. */
export type Setting =
  | { label: string; value: string; key?: undefined }
  | { key: string; label: string; on: boolean; note?: string; ask?: string }

export interface Section {
  id: string
  title: string
  rows: Setting[]
}

const fact = (label: string, value: string): Setting => ({ label, value })
const BREAK = "Wi-Fi drops for a few seconds while this changes."

export const createSections = (): Section[] => [
  {
    id: "wifi",
    title: "Wi-Fi",
    rows: [
      fact("6 GHz", "Channel 69, 320 MHz"),
      fact("5 GHz", "Channel 48, 160 MHz"),
      fact("2.4 GHz", "Channel 2, 40 MHz"),
      fact("Name", "Home Mesh"),
      fact("Guest network", "Off"),
      fact("IoT network", "Off"),
      fact("Multi-link (MLO)", "Off"),
      { key: "roam", label: "Fast roaming", on: true, ask: BREAK },
      { key: "beam", label: "Beamforming", on: true, ask: BREAK },
    ],
  },
  {
    id: "internet",
    title: "Internet",
    rows: [
      fact("Address", "203.0.113.42"),
      fact("Connection type", "Dynamic IP"),
      fact("Gateway", "203.0.113.1"),
      fact("DNS", "1.1.1.1, 9.9.9.9"),
      fact("IPv6", "On, 2001:db8::42"),
      fact("DNS over HTTPS", "On, Cloudflare"),
      fact("Last speed test", "942 down, 419 up (Mbps), 12 ms"),
    ],
  },
  {
    id: "local",
    title: "Local network",
    rows: [
      fact("Mode", "Router"),
      fact("Router address", "192.168.68.1"),
      fact("Address reservations", "1, Workstation"),
      fact("Port forwarding", "WireGuard, UDP 51820"),
      { key: "upnp", label: "UPnP", on: true },
      { key: "sip", label: "SIP helper", on: false },
    ],
  },
  {
    id: "security",
    title: "Security",
    rows: [
      { key: "iso", label: "Client isolation", on: false },
      fact("Blocked devices", "1, Unknown phone"),
      fact("Parental profiles", "Kids, 2 devices"),
      fact("HomeShield", "Web, IoT"),
    ],
  },
  {
    id: "decos",
    title: "Decos",
    rows: [
      { key: "led", label: "Night mode for the lights", on: true, note: "22:00 to 07:00" },
      fact("Scheduled restart", "Sunday, 05:00"),
      fact("Firmware", "Loft can update to 1.3.6"),
    ],
  },
]

/** Shown in access point mode, where another router does this. */
export const DONE_BY_ROUTER: [string, string][] = [
  ["Internet", "Internet address, IPv6, secure DNS"],
  ["Local network", "Address reservations, port forwarding, UPnP, SIP helper"],
  ["Security", "Client isolation, parental profiles, HomeShield"],
]

export const MESSAGES = [
  { title: "New device joined", text: "New phone joined through Loft", time: "Today 18:12", unread: true },
  { title: "Firmware update ready", text: "BE63 1.3.6 is ready for Loft", time: "Today 09:40", unread: false },
  { title: "Speed test finished", text: "942 Mbps down, 419 Mbps up", time: "Yesterday 23:53", unread: false },
]

export interface Call {
  time: string
  name: string
  opcode: string
  note: string
  ok: boolean
}

const call = (time: string, name: string, opcode: string, note: string, ok = true): Call => ({ time, name, opcode, note, ok })

const LATEST = [
  call("18:30:00", "device_list_speed", "0x422F", "612 bytes · 214 ms (pause 100, answer 96)"),
  call("18:29:59", "client_list_speed", "0x4014", "5230 bytes · 486 ms (pause 100, answer 240, 1 more part 122)"),
  call("18:29:51", "client_list", "0x4012", "123161 bytes · 8600 ms (pause 100, answer 2500, 15 more parts 6000)"),
  call("18:29:50", "device_list", "0x400F", "2410 bytes · 402 ms (pause 100, answer 288)"),
  call("18:29:42", "network_quality", "0x4265", "388 bytes · 655 ms (pause 400, answer 180, asked twice)"),
  call("18:29:41", "wifi_bands", "0x42F0", "1874 bytes · 377 ms (pause 100, answer 261)"),
  call("18:29:40", "upnp", "0x424A", "64 bytes · 190 ms (pause 100, answer 81)"),
  call("18:29:38", "sign-in", "", "ok · 2140 ms"),
]
const EARLIER: [string, number][] = [["18:29:08", 4], ["18:28:38", 2], ["18:28:08", 3], ["18:27:38", 2], ["18:27:08", 4], ["18:26:38", 2]]

const CALLS = [
  ...LATEST,
  ...EARLIER.flatMap(([time, count]) =>
    LATEST.slice(0, count).map((it, i) => ({ ...it, time: time.slice(0, 6) + String(Number(time.slice(6)) - i).padStart(2, "0") })),
  ),
]

export const NO_ANSWER = "The Deco accepted the sign-in but did not answer."

/** The log tells the same story as the strip under the page bar. */
export function callsIn(state: string): Call[] {
  switch (state) {
    case "partial":
      return [
        CALLS[0],
        call("18:29:59", "reservations", "0x40C0", "No answer · 5000 ms", false),
        ...CALLS.slice(1).map((it) =>
          it.name === "upnp" ? call(it.time, it.name, it.opcode, "The Deco answered with error 1 · 690 ms (pause 400, answer 190, asked twice)", false) : it,
        ),
      ]
    case "failed":
      return [call("18:42:04", "sign-in", "", `${NO_ANSWER} · 9120 ms`, false), ...CALLS]
    case "locked":
      return [call("18:42:04", "sign-in", "", "The Deco refused the email or password. · 1830 ms", false), ...CALLS]
    default:
      return CALLS
  }
}

export const KEYS: [string, string][] = [
  ["Known fingerprint", "SHA256:q3Jx8mVd1uYtR5oKzN7cWb2LhPfA9sEeGiT4kQwXn0M"],
  ["New fingerprint", "SHA256:Zb7Tn4HsKc0vLyP2dRgUj9XeM5aWfQ1iOoB8rNtC6xE"],
]
