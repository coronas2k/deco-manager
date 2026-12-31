import { describe, expect, it } from "vitest"
import {
  addressIn,
  connLabel,
  cpuLabel,
  formatTimestamp,
  kindLabel,
  memoryLabel,
  rateLabel,
  readTime,
  resourceLabel,
  speedTestLabel,
  unitTitle,
} from "./format"

describe("rateLabel", () => {
  it.each([
    [-1, "- -"],
    [0, "0 kbps"],
    [9, "9.0 kbps"],
    [850, "850 kbps"],
    [999, "999 kbps"],
    [1000, "1.0 Mbps"],
    [4200, "4.2 Mbps"],
    [9949, "9.9 Mbps"],
    [128_000, "128 Mbps"],
    [1_000_000, "1.0 Gbps"],
    [2_340_000, "2.3 Gbps"],
  ])("%d is %s", (kbps, text) => expect(rateLabel(kbps)).toBe(text))
})

describe("speedTestLabel", () => {
  it("uses the rate format and marks a missing direction", () => {
    expect(speedTestLabel(942_000, 419_000, null)).toBe("Down 942 Mbps · Up 419 Mbps")
    expect(speedTestLabel(942_000, 0, null)).toBe("Down 942 Mbps · Up --")
    expect(speedTestLabel(942_000, 419_000, 1797705000)).toBe(
      `Down 942 Mbps · Up 419 Mbps · ${formatTimestamp(1797705000)}`,
    )
  })
  it("says when there is no result", () => {
    expect(speedTestLabel(null, null, 1797705000)).toBe("No result")
    expect(speedTestLabel(0, 0, null)).toBe("No result")
  })
})

describe("resourceLabel", () => {
  it("reads the CPU as a percentage and memory as a fraction", () => {
    expect(resourceLabel(14, 0.5)).toBe("14% / 50%")
    expect(resourceLabel(1, 1)).toBe("1% / 100%")
    expect(resourceLabel(0, 62)).toBe("0% / 62%")
  })
  it("says what is unknown", () => {
    expect(resourceLabel(null, null)).toBe("Not reported")
    expect(resourceLabel(14, null)).toBe("14% / Not reported")
    expect(resourceLabel(null, 0.5)).toBe("Not reported / 50%")
    expect(resourceLabel(140, -1)).toBe("Not reported")
  })
})

it("names links and units", () => {
  expect(["band2_4", "band5_1", "band6_2", "mlo", "wired", "other"].map(connLabel)).toEqual([
    "2.4 GHz",
    "5 GHz",
    "6 GHz",
    "MLO",
    "Wired",
    "other",
  ])
  expect(unitTitle("Study", false)).toBe("Study")
  expect(unitTitle(" ", true)).toBe("Main Deco")
  expect(unitTitle("", false)).toBe("Deco satellite")
})

it("adds the date to a time that is not from today", () => {
  const read = 1797705000
  expect(readTime(read, read + 5)).toMatch(/^\d\d:\d\d:00$/)
  expect(readTime(read, read + 2 * 86_400)).toBe(formatTimestamp(read))
  expect(readTime(null, read)).toBe("")
  expect(readTime(0, read)).toBe("")
})

it("writes the CPU load and the memory in use, or nothing", () => {
  expect([cpuLabel(14), cpuLabel(0), cpuLabel(null), cpuLabel(-1), cpuLabel(101)]).toEqual(["14%", "0%", null, null, null])
  expect([memoryLabel(0.5), memoryLabel(1), memoryLabel(null)]).toEqual(["50%", "100%", null])
})

it("names the client type", () => {
  expect(["phone", "smart_tv", "PC", "iot-device", "game", "robot_vacuum", ""].map(kindLabel)).toEqual([
    "Phone",
    "TV",
    "PC",
    "IoT",
    "Game console",
    "robot vacuum",
    "",
  ])
})

describe("addressIn", () => {
  it.each([
    ["Dynamic IP · 203.0.113.42", "203.0.113.42"],
    ["203.0.113.1", "203.0.113.1"],
    ["On · dynamic_ip · 2001:db8::42", "2001:db8::42"],
    ["On · 2001:db8::1/64", "2001:db8::1/64"],
    ["On · ::ffff:192.0.2.1", "::ffff:192.0.2.1"],
    ["PPPoE", ""],
    ["On · 05:00", ""],
    ["Off", ""],
    ["", ""],
  ])("finds %s", (text, address) => expect(addressIn(text)).toBe(address))
})
