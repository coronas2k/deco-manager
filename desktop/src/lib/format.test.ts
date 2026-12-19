import { describe, expect, it } from "vitest"
import {
  connLabel,
  formatClockTime,
  formatTimestamp,
  internetHeading,
  isPrivateMac,
  kindLabel,
  qosLabel,
  rateLabel,
  resourceLabel,
  unitTitle,
} from "@/lib/format"

describe("rateLabel", () => {
  it("returns sentinel placeholder for negative rates", () => {
    expect(rateLabel(-1)).toBe("- -")
    expect(rateLabel(-0.01)).toBe("- -")
    expect(rateLabel(-1000)).toBe("- -")
  })

  it("formats zero as 0 kbps", () => {
    expect(rateLabel(0)).toBe("0 kbps")
  })

  it("formats kbps, Mbps, and Gbps using the ÷1000 adaptive precision cascade", () => {
    expect(rateLabel(0.5)).toBe("0.50 kbps")
    expect(rateLabel(0.99)).toBe("0.99 kbps")
    expect(rateLabel(1)).toBe("1.0 kbps")
    expect(rateLabel(9.5)).toBe("9.5 kbps")
    expect(rateLabel(10)).toBe("10 kbps")
    expect(rateLabel(500)).toBe("500 kbps")
    expect(rateLabel(999)).toBe("999 kbps")

    expect(rateLabel(1000)).toBe("1.0 Mbps")
    expect(rateLabel(9500)).toBe("9.5 Mbps")
    expect(rateLabel(12_500)).toBe("13 Mbps")
    expect(rateLabel(999_000)).toBe("999 Mbps")

    expect(rateLabel(1_000_000)).toBe("1.0 Gbps")
    expect(rateLabel(2_500_000)).toBe("2.5 Gbps")
    expect(rateLabel(10_000_000)).toBe("10 Gbps")
  })
})

describe("resourceLabel", () => {
  it("returns Not reported when both values are null or invalid", () => {
    expect(resourceLabel(null, null)).toBe("Not reported")
    expect(resourceLabel(-1, -0.5)).toBe("Not reported")
    expect(resourceLabel(Number.NaN, Number.NaN)).toBe("Not reported")
    expect(resourceLabel(Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY)).toBe("Not reported")
    expect(resourceLabel(101, 200)).toBe("Not reported")
    expect(resourceLabel(100.1, null)).toBe("Not reported")
  })

  it("converts HTTP fractional readings (<= 1) into rounded percentages", () => {
    expect(resourceLabel(0.5, 0.25)).toBe("50% / 25%")
    expect(resourceLabel(1, 0.126)).toBe("100% / 13%")
  })

  it("formats TMP percent readings (> 1 and <= 100) directly", () => {
    expect(resourceLabel(42, 68)).toBe("42% / 68%")
    expect(resourceLabel(100, 1.5)).toBe("100% / 2%")
  })

  it("treats 0 as a reported reading", () => {
    expect(resourceLabel(0, 0)).toBe("0% / 0%")
    expect(resourceLabel(0, null)).toBe("0% / Not reported")
    expect(resourceLabel(null, 0)).toBe("Not reported / 0%")
  })

  it("handles partial reporting when only one reading is valid", () => {
    expect(resourceLabel(0.5, null)).toBe("50% / Not reported")
    expect(resourceLabel(null, 60)).toBe("Not reported / 60%")
    expect(resourceLabel(0.5, Number.NaN)).toBe("50% / Not reported")
    expect(resourceLabel(105, 60)).toBe("Not reported / 60%")
  })
})

describe("internetHeading", () => {
  it("maps known internet states and falls back for unreported or unknown values", () => {
    expect(internetHeading("online")).toBe("Internet: Online")
    expect(internetHeading("offline")).toBe("Internet: Offline")
    expect(internetHeading("unreported")).toBe("Internet: Not reported")
    expect(internetHeading("")).toBe("Internet: Not reported")
    expect(internetHeading("degraded")).toBe("Internet: Not reported")
    expect(internetHeading("ONLINE")).toBe("Internet: Not reported")
  })
})

describe("connLabel", () => {
  it("maps known interface identifiers to display labels", () => {
    expect(connLabel("band2_4")).toBe("2.4 GHz")
    expect(connLabel("band5")).toBe("5 GHz")
    expect(connLabel("band5_1")).toBe("5 GHz")
    expect(connLabel("band5_2")).toBe("5 GHz")
    expect(connLabel("band6")).toBe("6 GHz")
    expect(connLabel("band6_2")).toBe("6 GHz")
    expect(connLabel("mlo")).toBe("MLO")
    expect(connLabel("wired")).toBe("Wired")
    expect(connLabel("main")).toBe("Main")
    expect(connLabel("zigbee")).toBe("Zigbee")
    expect(connLabel("bluetooth")).toBe("Bluetooth")
  })

  it("returns em dash for empty strings and passes unknown strings through", () => {
    expect(connLabel("")).toBe("—")
    expect(connLabel("powerline")).toBe("powerline")
    expect(connLabel("band7_custom")).toBe("band7_custom")
  })
})

describe("qosLabel", () => {
  it("formats unreported QoS when both down and up are null", () => {
    expect(qosLabel(null, null)).toBe("QoS bandwidth setting: Not reported")
  })

  it("formats partial QoS settings when only one direction is reported", () => {
    expect(qosLabel(500_000, null)).toBe(
      "QoS bandwidth setting: Down 500 Mbps · Up Not reported",
    )
    expect(qosLabel(null, 50_000)).toBe(
      "QoS bandwidth setting: Down Not reported · Up 50 Mbps",
    )
  })

  it("formats both directions with rateLabel when populated", () => {
    expect(qosLabel(1_000_000, 100_000)).toBe(
      "QoS bandwidth setting: Down 1.0 Gbps · Up 100 Mbps",
    )
    expect(qosLabel(0, 500)).toBe("QoS bandwidth setting: Down 0 kbps · Up 500 kbps")
  })
})

describe("kindLabel", () => {
  it("normalizes known device kinds case-insensitively across separators", () => {
    expect(kindLabel("phone")).toBe("Phone")
    expect(kindLabel("Phone")).toBe("Phone")
    expect(kindLabel("tablet")).toBe("Tablet")
    expect(kindLabel("laptop")).toBe("Laptop")

    expect(kindLabel("pc")).toBe("PC")
    expect(kindLabel("desktop")).toBe("PC")
    expect(kindLabel("computer")).toBe("PC")

    expect(kindLabel("printer")).toBe("Printer")

    expect(kindLabel("iot")).toBe("IoT")
    expect(kindLabel("iot_device")).toBe("IoT")
    expect(kindLabel("IoT-Device")).toBe("IoT")

    expect(kindLabel("tv")).toBe("TV")
    expect(kindLabel("smarttv")).toBe("TV")
    expect(kindLabel("smart_tv")).toBe("TV")
    expect(kindLabel("entertainment")).toBe("TV")

    expect(kindLabel("game")).toBe("Game console")
    expect(kindLabel("console")).toBe("Game console")
    expect(kindLabel("game_console")).toBe("Game console")

    expect(kindLabel("watch")).toBe("Watch")
    expect(kindLabel("wearable")).toBe("Watch")
  })

  it("returns em dash for empty kinds and replaces underscores with spaces for unknown kinds", () => {
    expect(kindLabel("")).toBe("—")
    expect(kindLabel("   ")).toBe("—")
    expect(kindLabel("smart_speaker")).toBe("smart speaker")
    expect(kindLabel("home_security_cam")).toBe("home security cam")
  })
})

describe("unitTitle", () => {
  it("returns nickname when non-blank", () => {
    expect(unitTitle("Living Room", true)).toBe("Living Room")
    expect(unitTitle("Office", false)).toBe("Office")
    expect(unitTitle("  Hallway  ", false)).toBe("  Hallway  ")
  })

  it("falls back to Main Deco or Deco satellite for empty or whitespace-only nicknames", () => {
    expect(unitTitle("", true)).toBe("Main Deco")
    expect(unitTitle("   \t\n ", true)).toBe("Main Deco")
    expect(unitTitle("", false)).toBe("Deco satellite")
    expect(unitTitle("   ", false)).toBe("Deco satellite")
  })
})

describe("isPrivateMac", () => {
  it("identifies locally administered unicast MAC addresses across separators", () => {
    expect(isPrivateMac("02:11:22:33:44:55")).toBe(true)
    expect(isPrivateMac("A6-BB-CC-DD-EE-FF")).toBe(true)
    expect(isPrivateMac("fe:12:34:56:78:9a")).toBe(true)
    expect(isPrivateMac("00:11:22:33:44:55")).toBe(false)
    expect(isPrivateMac("D8:0D:17:AA:BB:CC")).toBe(false)
    expect(isPrivateMac("03:11:22:33:44:55")).toBe(false)
    expect(isPrivateMac("not-a-mac")).toBe(false)
    expect(isPrivateMac("")).toBe(false)
  })
})

describe("formatTimestamp and formatClockTime", () => {
  it("returns empty string for null, undefined, non-positive, or non-finite values", () => {
    const invalidInputs = [
      null,
      undefined,
      0,
      -1,
      -1_700_000_000,
      Number.NaN,
      Number.POSITIVE_INFINITY,
      Number.NEGATIVE_INFINITY,
      Number.MAX_VALUE,
    ]
    for (const input of invalidInputs) {
      expect(formatTimestamp(input)).toBe("")
      expect(formatClockTime(input)).toBe("")
    }
  })

  it("formats valid Unix seconds and produces identical output for equivalent Unix milliseconds", () => {
    const seconds = 1_700_000_000
    const millis = seconds * 1000
    const expectedTimestamp = new Intl.DateTimeFormat(undefined, {
      month: "short",
      day: "numeric",
      hour: "numeric",
      minute: "2-digit",
    }).format(new Date(millis))
    const expectedClockTime = new Intl.DateTimeFormat(undefined, {
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hourCycle: "h23",
    }).format(new Date(millis))

    expect(formatTimestamp(seconds)).toBe(expectedTimestamp)
    expect(formatTimestamp(millis)).toBe(formatTimestamp(seconds))
    expect(formatTimestamp(seconds)).not.toBe("")

    expect(formatClockTime(seconds)).toBe(expectedClockTime)
    expect(formatClockTime(millis)).toBe(formatClockTime(seconds))
    expect(formatClockTime(seconds)).not.toBe("")
  })
})
