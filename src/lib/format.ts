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
function speedLabel(kbps: number | null): string {
  return kbps ? rateLabel(kbps) : "--"
}

export function speedTestLabel(down: number | null, up: number | null, whenUnix: number | null): string {
  if (!down && !up) return "No result"
  const when = formatTimestamp(whenUnix)
  return [`Down ${speedLabel(down)}`, `Up ${speedLabel(up)}`, when].filter(Boolean).join(" · ")
}

function percentText(percent: number | null): string {
  if (percent === null || !Number.isFinite(percent) || percent < 0 || percent > 100) return "Not reported"
  return `${Math.round(percent)}%`
}

/** The snapshot holds the CPU as a percentage and memory as a fraction. */
export function resourceLabel(cpu: number | null, mem: number | null): string {
  const c = percentText(cpu)
  const m = percentText(mem !== null && mem <= 1 ? mem * 100 : mem)
  return c === m && c === "Not reported" ? c : `${c} / ${m}`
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
      return iface
  }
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
