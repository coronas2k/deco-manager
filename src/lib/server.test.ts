import { afterEach, beforeEach, expect, it, vi } from "vitest"
import { emptySnapshot } from "./empty-snapshot"
import { post, receiveSnapshots, signOut, whenSignedOut } from "./server"

class Stream {
  static all: Stream[] = []
  static get open() {
    return Stream.all.filter((it) => !it.closed).length
  }
  closed = false
  onmessage?: (event: { data: string }) => void
  onerror?: () => void
  constructor() {
    Stream.all.push(this)
  }
  close() {
    this.closed = true
  }
}

const last = () => Stream.all[Stream.all.length - 1]
const deliver = () => last().onmessage?.({ data: JSON.stringify(emptySnapshot()) })
const page = Object.assign(new EventTarget(), { visibilityState: "visible" })
const turn = (state: "visible" | "hidden") => {
  page.visibilityState = state
  page.dispatchEvent(new Event("visibilitychange"))
}

let answer: () => Promise<Response>
const asked: string[] = []
const seen = { shown: 0, reachable: [] as boolean[], signedOut: 0 }
let stop = () => {}
const start = () => {
  stop = receiveSnapshots(
    () => seen.shown++,
    (is) => seen.reachable.push(is),
  )
}

beforeEach(() => {
  vi.useFakeTimers()
  Stream.all = []
  asked.length = 0
  Object.assign(seen, { shown: 0, reachable: [], signedOut: 0 })
  page.visibilityState = "visible"
  answer = async () => Response.json(emptySnapshot())
  vi.stubGlobal("EventSource", Stream)
  vi.stubGlobal("document", page)
  vi.stubGlobal("fetch", (url: string) => {
    asked.push(url)
    return answer()
  })
  whenSignedOut(() => seen.signedOut++)
})
afterEach(() => {
  stop()
  vi.unstubAllGlobals()
  vi.useRealTimers()
})

it("has a stream only while the page is visible", () => {
  page.visibilityState = "hidden"
  start()
  expect(Stream.open).toBe(0)
  turn("visible")
  expect(Stream.open).toBe(1)
  turn("hidden")
  expect(Stream.open).toBe(0)
  turn("visible")
  stop()
  turn("visible")
  expect(Stream.open).toBe(0)
})

it("opens the next stream at once when the server ends one", async () => {
  start()
  deliver()
  await vi.advanceTimersByTimeAsync(120_000)
  last().onerror?.()
  await vi.advanceTimersByTimeAsync(0)
  expect(Stream.open).toBe(1)
  expect(Stream.all).toHaveLength(2)
  expect(seen.reachable).not.toContain(false)
})

it("does not hurry when every stream ends at once", async () => {
  start()
  deliver()
  last().onerror?.()
  await vi.advanceTimersByTimeAsync(2900)
  expect(Stream.all).toHaveLength(1)
  await vi.advanceTimersByTimeAsync(200)
  expect(Stream.all).toHaveLength(2)
})

it("says that the server is gone, and goes on trying", async () => {
  start()
  deliver()
  answer = async () => Promise.reject(new TypeError("refused"))
  last().onerror?.()
  await vi.advanceTimersByTimeAsync(3000)
  last().onerror?.()
  await vi.advanceTimersByTimeAsync(0)
  expect(seen.reachable.at(-1)).toBe(false)
  await vi.advanceTimersByTimeAsync(3000)
  deliver()
  expect(seen.reachable.at(-1)).toBe(true)
  // Only reads: coming back never asks for a sign-in to the Deco.
  expect(new Set(asked)).toEqual(new Set(["/api/current_snapshot"]))
})

it("notices that the sign-in has ended", async () => {
  start()
  answer = async () => Response.json("Sign in to this server first.", { status: 401 })
  last().onerror?.()
  await vi.advanceTimersByTimeAsync(0)
  expect(seen.signedOut).toBe(1)
})

it("stays quiet when the page is hidden while it asks", async () => {
  start()
  let refuse = () => {}
  answer = () => new Promise((_, reject) => (refuse = () => reject(new TypeError("refused"))))
  last().onerror?.()
  turn("hidden")
  refuse()
  await vi.advanceTimersByTimeAsync(10_000)
  expect(seen.reachable).toEqual([])
  expect(Stream.open).toBe(0)
})

it("passes on what the server says, and nothing a proxy says", async () => {
  answer = async () => Response.json("A sign-in is already running.", { status: 409 })
  await expect(post("connect")).rejects.toBe("A sign-in is already running.")
  answer = async () => new Response("<html>Bad gateway</html>", { status: 502 })
  await expect(post("connect")).rejects.toBe("The server does not answer.")
  expect(seen.signedOut).toBe(0)
  answer = async () => Response.json(null)
  await signOut()
  expect(seen.signedOut).toBe(1)
})
