import { expect, test } from "vitest"
import { callCount, callName, callSummary, callTime, logText, newCalls } from "~/lib/call-log"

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

test("counts the calls for the sentence above them", () => {
  expect(callCount([line(true)])).toBe("1 call")
  expect(callCount([line(true), line(true)])).toBe("2 calls")
  expect(callCount([line(true), line(false)])).toBe("1 ok, 1 failed")
})

test("tells the name of a call from its number", () => {
  expect(callName("client_list 0x4012")).toEqual({ name: "client_list", opcode: "0x4012" })
  expect(callName("ssh login")).toEqual({ name: "ssh login", opcode: "" })
  expect(callName("0x4012")).toEqual({ name: "0x4012", opcode: "" })
})

test("knows how many calls are new", () => {
  const log = (...notes: string[]) => notes.map((note) => ({ ...line(true), note }))
  expect(newCalls(log("b", "a"), log("b", "a"))).toBe(0)
  expect(newCalls(log("b", "a"), log("d", "c", "b", "a"))).toBe(2)
  // The oldest one drops out.
  expect(newCalls(log("c", "b", "a"), log("d", "c", "b"))).toBe(1)
  // The same call again.
  expect(newCalls(log("a", "a"), log("a", "a", "a"))).toBe(1)
  expect(newCalls(log("a"), log("c", "b"))).toBe(2)
})
