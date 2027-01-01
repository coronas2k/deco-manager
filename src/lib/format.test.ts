import { describe, expect, it } from "vitest"
import {
  addressIn,
  connLabel,
  cpuLabel,
  formatTimestamp,
  isPrivateMac,
  kindLabel,
  memoryLabel,
  rateLabel,
  readTime,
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

it("names links", () => {
  expect(["band2_4", "band5_1", "band6_2", "mlo", "wired", "other"].map(connLabel)).toEqual([
    "2.4 GHz",
    "5 GHz",
    "6 GHz",
    "MLO",
    "Wired",
    "other",
  ])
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

it("names client types", () => {
  expect(["phone", "SMART_TV", "game-console", "desktop", "", "door_bell"].map(kindLabel)).toEqual([
    "Phone",
    "TV",
    "Game console",
    "PC",
    "",
    "door bell",
  ])
})

it("knows a private address", () => {
  expect(isPrivateMac("A6:11:22:33:44:55")).toBe(true)
  expect(isPrivateMac("a4-11-22-33-44-55")).toBe(false)
  expect(isPrivateMac("03:11:22:33:44:55")).toBe(false)
  expect(isPrivateMac("A6:11")).toBe(false)
})
