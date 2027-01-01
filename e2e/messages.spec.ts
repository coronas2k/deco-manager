import type { Page } from "@playwright/test"
import type { UiMessage } from "../src/bindings/UiMessage.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { connected, emit, expect, expectAccessible, recordedSnapshot, test } from "./fixtures.ts"
import { main, nav, show, sideways } from "./pages.ts"

const items = (page: Page) => main(page).getByRole("listitem")
const NOTE = "Read-only. Approving requests stays in the Deco mobile app."
const message = (changes: Partial<UiMessage>): UiMessage => ({ title: "", detail: "", time_unix: 0, read: true, ...changes })

async function openMessages(page: Page, changes: Partial<UiSnapshot> = {}): Promise<void> {
  await connected(page, changes)
  await show(page, "Messages")
}

test.use({ viewport: { width: 960, height: 640 } })

test("names the messages in words and marks the unread ones", async ({ page }) => {
  await openMessages(page)
  await expect(nav(page).getByRole("button", { name: "Messages, 1 unread" })).toBeVisible()
  await expect(items(page)).toHaveCount(2)
  await expect(items(page).nth(0)).toContainText("New device joined")
  await expect(items(page).nth(0)).toContainText("Studio Tablet joined the network")
  await expect(items(page).nth(0)).toContainText("New, Apr 18, 12:01 AM")
  await expect(items(page).nth(1)).toContainText("Firmware update available")
  await expect(items(page).nth(1)).toContainText(/ready\s*Apr 17, 11:20 PM/)
  await expect(items(page).getByRole("button")).toHaveCount(0)
  await expect(main(page)).toContainText(NOTE)
  await expectAccessible(page)
})

test("leaves out what a message does not have, and shows its text as text", async ({ page }) => {
  await openMessages(page, {
    messages: [message({}), message({ read: false }), message({ title: "<i>Hello</i>", detail: "W".repeat(200) })],
  })
  await expect(items(page)).toHaveText(["Message", /^Message\s*New$/, /^<i>Hello<\/i>/])
  await page.setViewportSize({ width: 320, height: 568 })
  await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
})

test("tells not reported, a count without text and none apart", async ({ page }) => {
  await openMessages(page, { messages: [], messages_reported: false, message_count: 0 })
  await expect(main(page)).toContainText("Not reported")
  await expect(main(page)).toContainText("Deco does not ask for messages, because reading them might mark them as read.")
  await expect(main(page)).toContainText(NOTE)
  await emit(page, recordedSnapshot({ messages: [], message_count: 3 }))
  await expect(main(page)).toContainText("3 messages")
  await expect(main(page)).toContainText("The Deco reported a count but no text.")
  await expect(main(page)).toContainText(NOTE)
  await emit(page, recordedSnapshot({ messages: [], message_count: 0 }))
  await expect(main(page)).toContainText("No messages")
  await expect(main(page)).not.toContainText("The Deco reported a count but no text.")
  await expect(main(page)).toContainText(NOTE)
})
