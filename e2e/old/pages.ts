import type { Page } from "@playwright/test"
import { expect } from "../fixtures.ts"

export const nav = (page: Page) => page.getByRole("navigation", { name: "Main" })
export const title = (page: Page) => page.getByRole("heading", { level: 1 })
export const main = (page: Page) => page.getByRole("main")

export const SCREENS = [
  "Overview",
  "Clients",
  "Deco units",
  "Wi-Fi",
  "Internet",
  "Local network",
  "Security",
  "Messages",
  "Connection",
  "About",
]

/** Opens a screen from the sidebar or a tab, or from More on a phone. */
export async function show(page: Page, name: string): Promise<void> {
  const more = nav(page).getByRole("button", { name: /^More/ })
  const item = new RegExp(`^${name}`)
  if ((await more.isVisible()) && !["Overview", "Clients"].includes(name)) {
    await more.click()
    await main(page).getByRole("button", { name: item }).click()
  } else {
    await nav(page).getByRole("button", { name: item }).click()
  }
  await expect(title(page)).toHaveText(name)
}
