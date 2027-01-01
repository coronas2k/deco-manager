import { expect, test } from "vitest"
import { callSummary, callTime, logText } from "~/lib/call-log"

const line = (ok: boolean) => ({ when: "18:30:00", endpoint: "0x4012", note: "Clients", ok })

test("sums the calls up and names failures", () => {
  expect(callSummary([])).toBe("No calls yet")
  expect(callSummary([line(true)])).toBe("1 call")
  expect(callSummary([line(true), line(true)])).toBe("2 calls")
  expect(callSummary([line(true), line(true), line(true), line(false)])).toBe("3 ok · 1 failed")
  expect(callSummary([line(false)])).toBe("0 ok · 1 failed")
})

test("shows Unix seconds as a time of this place", () => {
  const at = new Date(2026, 5, 1, 18, 30, 5).getTime() / 1000
  expect(callTime(String(at), at + 60)).toBe("18:30:05")
  expect(callTime(String(at), at + 86_400)).toBe("Jun 1, 6:30 PM")
  expect(callTime("18:30:00", at)).toBe("18:30:00")
})

test("copies the four values that are on screen", () => {
  expect(logText([line(false), line(true)])).toBe("18:30:00\t0x4012\tClients\terror\n18:30:00\t0x4012\tClients\tok")
})
