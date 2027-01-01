import { expect, test } from "vitest"
import { cn } from "./utils"

test("a text size and a text colour stay side by side", () => {
  expect(cn("text-body text-foreground")).toBe("text-body text-foreground")
  expect(cn("text-body", "text-caption")).toBe("text-caption")
})
