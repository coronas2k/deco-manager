import { expect, it } from "vitest"
import { isPhoneSystem } from "./platform"

it("tells phones and tablets from computers", () => {
  expect(isPhoneSystem("Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36", 5)).toBe(true)
  expect(isPhoneSystem("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)", 5)).toBe(true)
  expect(isPhoneSystem("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15", 5)).toBe(true)
  expect(isPhoneSystem("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15", 0)).toBe(false)
  expect(isPhoneSystem("Mozilla/5.0 (Windows NT 10.0; Win64; x64)", 10)).toBe(false)
  expect(isPhoneSystem("Mozilla/5.0 (X11; Linux x86_64)", 10)).toBe(false)
})
