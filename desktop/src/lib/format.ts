export function internetHeading(internet: string): string {
  switch (internet) {
    case "online":
      return "Internet: Online"
    case "offline":
      return "Internet: Offline"
    default:
      return "Internet: Not reported"
  }
}

function percentText(v: number | null): string | null {
  if (v === null || !Number.isFinite(v) || v < 0) return null
  // HTTP readings are fractions (0.5 = 50%). TMP readings are already percents.
  const pct = v <= 1 ? v * 100 : v
  if (pct > 100) return null
  return `${Math.round(pct)}%`
}

export function resourceLabel(cpu: number | null, mem: number | null): string {
  const c = percentText(cpu)
  const m = percentText(mem)
  if (c === null && m === null) return "Not reported"
  if (c !== null && m !== null) return `${c} / ${m}`
  if (c !== null) return `${c} / Not reported`
  return `Not reported / ${m}`
}

export function rateLabel(kbps: number): string {
  if (kbps < 0) return "- -"
  if (kbps === 0) return "0 kbps"
  let value: number
  let unit: string
  if (kbps < 1000) {
    value = kbps
    unit = "kbps"
  } else if (kbps < 1_000_000) {
    value = kbps / 1000
    unit = "Mbps"
  } else {
    value = kbps / 1_000_000
    unit = "Gbps"
  }
  const digits = value < 1 ? 2 : value < 10 ? 1 : 0
  return `${value.toFixed(digits)} ${unit}`
}

export function connLabel(iface: string): string {
  switch (iface) {
    case "band2_4":
      return "2.4 GHz"
    case "band5":
    case "band5_1":
    case "band5_2":
      return "5 GHz"
    case "band6":
    case "band6_2":
      return "6 GHz"
    case "mlo":
      return "MLO"
    case "wired":
      return "Wired"
    case "main":
      return "Main"
    case "zigbee":
      return "Zigbee"
    case "bluetooth":
      return "Bluetooth"
    default:
      return iface || "—"
  }
}

export function qosLabel(down: number | null, up: number | null): string {
  if (down === null && up === null) {
    return "QoS bandwidth setting: Not reported"
  }
  const downText = down !== null ? rateLabel(down) : "Not reported"
  const upText = up !== null ? rateLabel(up) : "Not reported"
  return `QoS bandwidth setting: Down ${downText} · Up ${upText}`
}

export function kindLabel(kind: string): string {
  const key = kind.toLowerCase().replace(/[\s_-]/g, "")
  switch (key) {
    case "phone":
      return "Phone"
    case "tablet":
      return "Tablet"
    case "laptop":
      return "Laptop"
    case "pc":
    case "desktop":
    case "computer":
      return "PC"
    case "printer":
      return "Printer"
    case "iot":
    case "iotdevice":
      return "IoT"
    case "tv":
    case "smarttv":
    case "entertainment":
      return "TV"
    case "game":
    case "gameconsole":
    case "console":
      return "Game console"
    case "watch":
    case "wearable":
      return "Watch"
    case "":
      return "—"
    default:
      return kind.replace(/_/g, " ")
  }
}

export function unitTitle(nickname: string, main: boolean): string {
  if (nickname.trim()) return nickname
  return main ? "Main Deco" : "Deco satellite"
}

export function isPrivateMac(mac: string): boolean {
  const hex = mac.replace(/[^0-9a-fA-F]/g, "")
  if (hex.length !== 12) return false
  const firstOctet = Number.parseInt(hex.slice(0, 2), 16)
  return (firstOctet & 0x02) !== 0 && (firstOctet & 0x01) === 0
}

const timestampFormatter = new Intl.DateTimeFormat(undefined, {
  month: "short",
  day: "numeric",
  hour: "numeric",
  minute: "2-digit",
})

const clockTimeFormatter = new Intl.DateTimeFormat(undefined, {
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
  hourCycle: "h23",
})

function unixToDate(unix: number | null | undefined): Date | null {
  if (unix === null || unix === undefined || !Number.isFinite(unix) || unix <= 0) {
    return null
  }
  const ms = unix > 1e12 ? unix : unix * 1000
  const date = new Date(ms)
  return Number.isNaN(date.getTime()) ? null : date
}

export function formatTimestamp(unix: number | null | undefined): string {
  const date = unixToDate(unix)
  return date ? timestampFormatter.format(date) : ""
}

export function formatClockTime(unix: number | null | undefined): string {
  const date = unixToDate(unix)
  return date ? clockTimeFormatter.format(date) : ""
}