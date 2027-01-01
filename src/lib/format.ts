/** Text for one rate. A rate below zero means that none was reported. */
export function rateLabel(kbps: number): string {
  if (kbps < 0) return "- -"
  if (kbps === 0) return "0 kbps"
  if (kbps < 1000) return withUnit(kbps, "kbps")
  if (kbps < 1_000_000) return withUnit(kbps / 1000, "Mbps")
  return withUnit(kbps / 1_000_000, "Gbps")
}

function withUnit(value: number, unit: string): string {
  const digits = value < 1 ? 2 : value < 10 ? 1 : 0
  return `${value.toFixed(digits)} ${unit}`
}

/** A speed test stores zero when it has no result for that direction. */
export function speedLabel(kbps: number | null): string {
  return kbps ? rateLabel(kbps) : "--"
}

export function speedTestLabel(down: number | null, up: number | null, whenUnix: number | null): string {
  if (!down && !up) return "No result"
  const when = formatTimestamp(whenUnix)
  return [`Down ${speedLabel(down)}`, `Up ${speedLabel(up)}`, when].filter(Boolean).join(" · ")
}

function percentLabel(percent: number | null): string | null {
  if (percent === null || !Number.isFinite(percent) || percent < 0 || percent > 100) return null
  return `${Math.round(percent)}%`
}

/** The snapshot holds the CPU load as a percentage. Null when there is no usable value. */
export const cpuLabel = percentLabel

/** The snapshot holds the memory in use as a fraction. */
export function memoryLabel(mem: number | null): string | null {
  return percentLabel(mem !== null && mem <= 1 ? mem * 100 : mem)
}

export function resourceLabel(cpu: number | null, mem: number | null): string {
  const missing = "Not reported"
  const c = cpuLabel(cpu) ?? missing
  const m = memoryLabel(mem) ?? missing
  return c === m && c === missing ? c : `${c} / ${m}`
}

/** The address inside a text such as "Dynamic IP · 203.0.113.42". Empty when there is none. */
export function addressIn(text: string): string {
  return text.split(" · ").find((part) => IPV4.test(part) || IPV6.test(part)) ?? ""
}

const IPV4 = /^\d{1,3}(\.\d{1,3}){3}$/
const IPV6 = /^(?=.*:.*:)[\da-f:]+(\.\d{1,3}){0,3}(\/\d{1,3})?$/i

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
      return iface
  }
}

/** The client type in words. Empty when the router gave none. */
export function kindLabel(kind: string): string {
  switch (kind.toLowerCase().replace(/[\s_-]/g, "")) {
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
    default:
      return kind.replace(/_/g, " ").trim()
  }
}

/** A made-up address that a phone or laptop uses in place of its own. */
export function isPrivateMac(mac: string): boolean {
  const hex = mac.replace(/[^0-9a-f]/gi, "")
  if (hex.length !== 12) return false
  const firstOctet = Number.parseInt(hex.slice(0, 2), 16)
  return (firstOctet & 0x02) !== 0 && (firstOctet & 0x01) === 0
}

export function unitTitle(nickname: string, main: boolean): string {
  if (nickname.trim()) return nickname
  return main ? "Main Deco" : "Deco satellite"
}

const timestamp = new Intl.DateTimeFormat(undefined, {
  month: "short",
  day: "numeric",
  hour: "numeric",
  minute: "2-digit",
})

const clockTime = new Intl.DateTimeFormat(undefined, {
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
  hourCycle: "h23",
})

function toDate(unix: number | null): Date | null {
  if (unix === null || !Number.isFinite(unix) || unix <= 0) return null
  const date = new Date(unix * 1000)
  return Number.isNaN(date.getTime()) ? null : date
}

export function formatTimestamp(unix: number | null): string {
  const date = toDate(unix)
  return date ? timestamp.format(date) : ""
}

/** The clock time, or the date as well when the data is not from today. */
export function readTime(unix: number | null, nowUnix: number): string {
  const date = toDate(unix)
  if (!date) return ""
  const today = new Date(nowUnix * 1000).toDateString() === date.toDateString()
  return (today ? clockTime : timestamp).format(date)
}
