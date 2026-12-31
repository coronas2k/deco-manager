import { expect, test } from "@playwright/test"
import { readdirSync, readFileSync } from "node:fs"
import { calls, connected, emit, expectAccessible, recordedSnapshot } from "./fixtures.ts"
import { show } from "./pages.ts"

// `npm run test:trial` opens the trial build. Every other run opens the normal one.
const trial = process.env.DECO_DIST === "dist-trial"
const ANSWER = '{\n  "enable": true,\n  "time_begin": "1320"\n}'

test.describe("trial build", () => {
  test.skip(!trial, "needs dist-trial")

  test("shows the answer about the light word for word, and no control", async ({ page }) => {
    await connected(page, {}, { answers: { light_reply: ANSWER } })
    await show(page, "Deco units")
    const answer = page.getByRole("region", { name: "Answer about the status light" })
    await expect(answer.locator("pre")).toHaveText(ANSWER, { useInnerText: true })
    await expect(page.getByText("This build only reads")).toBeVisible()
    await expect(page.getByRole("switch")).toHaveCount(0)
    await expect(page.getByRole("checkbox")).toHaveCount(0)
    await expectAccessible(page)
  })

  test("says when there is no answer yet, and asks again with new data", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await expect(page.getByText("Not read yet")).toBeVisible()
    const before = await calls(page, "light_reply")
    await emit(page, recordedSnapshot())
    await expect.poll(() => calls(page, "light_reply")).toBeGreaterThan(before)
  })
})

test("a normal build has nothing of the trial", () => {
  test.skip(trial, "needs dist")
  const folder = new URL("../dist/assets/", import.meta.url)
  const scripts = readdirSync(folder).filter((name) => name.endsWith(".js"))
  expect(scripts.length).toBeGreaterThan(0)
  for (const name of scripts) {
    expect(readFileSync(new URL(name, folder), "utf8")).not.toMatch(/light_reply|Status light trial/)
  }
})
