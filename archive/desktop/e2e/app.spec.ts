import { expect, test, type Page } from "@playwright/test"
import {
  DISCOVERED_UNITS,
  FIXED_REFRESHED_AT_UNIX,
  makeConnectedSnapshot,
  makeDisconnectedSnapshot,
} from "./fixtures/snapshot"
import { getRecordedCalls, installTauriMock } from "./tauri-mock"

function watchPageErrors(page: Page): string[] {
  const errors: string[] = []
  page.on("pageerror", (err) => errors.push(err.message))
  return errors
}

test.describe("Deco Desktop E2E & Screenshot Verification", () => {
  test("renders all 9 connected screens with accurate data and visual baselines", async ({
    page,
  }) => {
    const errors = watchPageErrors(page)
    const connected = makeConnectedSnapshot()

    await installTauriMock(page, {
      initialSnapshot: connected,
      savedLogin: { host: "192.168.15.165", email: "user@example.com" },
    })

    await page.goto("/")

    // 1. Dashboard
    await expect(page.getByRole("banner")).toContainText("Dashboard")
    await expect(page.getByText("18:30:00")).toBeVisible()
    await expect(page.getByText("3/3 online")).toBeVisible()
    await expect(page.getByText("3/4 online")).toBeVisible()
    await expect(page.getByText("16% / 50%")).toBeVisible()
    await expect(page).toHaveScreenshot("dashboard-dark.png")

    // 2. Deco Units
    await page.getByRole("button", { name: "Deco Units" }).click()
    await expect(page.getByRole("banner")).toContainText("Deco Units")
    await expect(page.getByText("3rd Floor")).toBeVisible()
    await expect(page.getByText("CPU / RAM 16% / 50%")).toBeVisible()
    await expect(page.getByText("On · Weekly (Sun) · 05:00")).toBeVisible()
    await expect(
      page.getByText("Update 1.3.6 Build 26111812 Rel. 22591"),
    ).toHaveCount(2)
    await expect(page).toHaveScreenshot("units-dark.png")

    // 3. Clients
    await page.getByRole("button", { name: "Clients" }).click()
    await expect(page.getByRole("banner")).toContainText("Clients")
    await expect(page.getByText("Workstation")).toBeVisible()
    await expect(page.getByText("Priority")).toBeVisible()
    await expect(page.getByText("Paused")).toBeVisible()
    await expect(page.getByText("Private MAC")).toHaveCount(2)
    await expect(page).toHaveScreenshot("clients-dark.png")

    // 4. Wi-Fi
    await page.getByRole("button", { name: "Wi-Fi" }).click()
    await expect(page.getByRole("banner")).toContainText("Wi-Fi")
    await expect(page.getByText("HomeMesh 6GHz · ch 85 · 320 MHz")).toBeVisible()
    await expect(page.getByText("Fast Roaming (802.11r)")).toBeVisible()
    await expect(page.getByText("Beamforming")).toBeVisible()
    await expect(page.getByText("Client Isolation")).toBeVisible()
    await expect(page).toHaveScreenshot("wifi-dark.png")

    // 5. Network
    await page.getByRole("button", { name: "Network" }).click()
    await expect(page.getByRole("banner")).toContainText("Network")
    await expect(page.getByText("192.168.68.1 · 255.255.252.0")).toBeVisible()
    await expect(page.getByText("WireGuard")).toBeVisible()
    await expect(page.getByText("Lab Subnet")).toBeVisible()
    await expect(page).toHaveScreenshot("network-dark.png", { fullPage: true })

    // 6. Security
    await page.getByRole("button", { name: "Security" }).click()
    await expect(page.getByRole("banner")).toContainText("Security")
    await expect(
      page.getByText("Channels optimal · 3 alerts (upnp, wps, firmware ver)"),
    ).toBeVisible()
    await expect(page.getByText("Block list · Guest isolated")).toBeVisible()
    await expect(page.getByText("Kids")).toBeVisible()
    await expect(page.getByText("Unknown Laptop")).toBeVisible()
    await expect(page).toHaveScreenshot("security-dark.png")

    // 7. Messages
    await page.getByRole("button", { name: "Messages" }).click()
    await expect(page.getByRole("banner")).toContainText("Messages")
    await expect(page.getByText("Firmware update available")).toBeVisible()
    await expect(page.getByText("Unread")).toBeVisible()
    await expect(page).toHaveScreenshot("messages-dark.png")

    // 8. Services (with expanded TMP call log)
    await page.getByRole("button", { name: "Services" }).click()
    await expect(page.getByRole("banner")).toContainText("Services")
    await expect(page.getByText("4 calls")).toBeVisible()
    await page.getByRole("button", { name: /TMP call log/ }).click()
    await expect(page.getByText("network_quality 0x4265")).toBeVisible()
    await expect(page).toHaveScreenshot("services-dark.png")

    // 9. About
    await page.getByRole("button", { name: "About" }).click()
    await expect(page.getByRole("banner")).toContainText("About")
    await expect(page.getByText("TMP channel over SSH")).toBeVisible()
    await expect(page.getByText("None", { exact: true })).toBeVisible()
    await expect(page).toHaveScreenshot("about-dark.png")

    expect(errors).toEqual([])
  })

  test("filters and searches clients interactively", async ({ page }) => {
    const errors = watchPageErrors(page)

    await installTauriMock(page, {
      initialSnapshot: makeConnectedSnapshot(),
      savedLogin: { host: "192.168.15.165", email: "user@example.com" },
    })

    await page.goto("/")
    await page.getByRole("button", { name: "Clients" }).click()
    await expect(page.locator("tbody tr")).toHaveCount(4)

    // Filter by status: Online
    await page.getByLabel("Filter by status").selectOption("online")
    await expect(page.locator("tbody tr")).toHaveCount(3)
    await expect(page.getByText("Showing 3 of 4")).toBeVisible()

    // Filter by linked Deco unit: First Floor
    await page
      .getByLabel("Filter by Deco unit")
      .selectOption("30-68-93-A9-5B-C2")
    await expect(page.locator("tbody tr")).toHaveCount(2)
    await expect(page.getByText("Showing 2 of 4")).toBeVisible()

    // Search query narrows to single client
    await page.getByPlaceholder(/Filter by name/i).fill("iPhone")
    await expect(page.locator("tbody tr")).toHaveCount(1)
    await expect(page.getByText("Living Room iPhone")).toBeVisible()

    expect(errors).toEqual([])
  })

  test("switches appearance to Light mode, toggles auto-refresh, and refreshes data manually", async ({
    page,
  }) => {
    const errors = watchPageErrors(page)
    const initial = makeConnectedSnapshot()
    const refreshed = makeConnectedSnapshot({
      pulled_at_unix: FIXED_REFRESHED_AT_UNIX,
      cpu: 22,
    })

    await installTauriMock(page, {
      initialSnapshot: initial,
      savedLogin: { host: "192.168.15.165", email: "user@example.com" },
      pullSnapshot: refreshed,
    })

    await page.goto("/")
    await expect(page.getByText("18:30:00")).toBeVisible()

    // Manual refresh triggers pull IPC and updates timestamp via snapshot event
    await page.getByRole("button", { name: "Refresh data now" }).click()
    await expect(page.getByText("18:31:00")).toBeVisible()
    await expect(page.getByText("22% / 50%")).toBeVisible()

    const calls = await getRecordedCalls(page)
    expect(calls.some((c) => c.cmd === "pull")).toBe(true)

    // Switch to Light theme and capture light-mode baseline
    await page.getByRole("button", { name: "Settings" }).click()
    await page.getByRole("menuitemradio", { name: "Light" }).click()
    await expect(page.locator("html")).toHaveClass(/light/)
    await expect(page).toHaveScreenshot("dashboard-light.png")

    // Turn auto-refresh Off and verify About reflects it
    await page.getByRole("button", { name: "Settings" }).click()
    await page.getByRole("menuitemradio", { name: "Off" }).click()
    await page.getByRole("button", { name: "About" }).click()
    await expect(
      page.getByText("On connect and on Refresh data now (auto-refresh off)"),
    ).toBeVisible()

    expect(errors).toEqual([])
  })

  test("discovers Deco units and connects from disconnected state", async ({
    page,
  }) => {
    const errors = watchPageErrors(page)

    await installTauriMock(page, {
      initialSnapshot: makeDisconnectedSnapshot(),
      savedLogin: null,
      discoveredUnits: DISCOVERED_UNITS,
      connectSnapshot: makeConnectedSnapshot(),
    })

    await page.goto("/")
    await expect(page.getByRole("banner")).toContainText("Services")
    await expect(page.getByText("Disconnected")).toBeVisible()
    await expect(page).toHaveScreenshot("services-disconnected-dark.png")

    // Trigger LAN discovery via combobox suggestions button
    await page.getByRole("button", { name: "Toggle suggestions" }).click()
    await expect(page.getByText("192.168.15.165")).toBeVisible()
    await page.getByText("192.168.15.165").click()

    await page.getByLabel("Account email").fill("user@example.com")
    await page.getByLabel("Account password").fill("example-pass")
    await page.getByRole("button", { name: "Connect" }).click()

    // Services shows connected controls and TMP call count once snapshot arrives
    await expect(page.getByRole("button", { name: "Disconnect" })).toBeVisible()
    await expect(page.getByText("4 calls")).toBeVisible()

    // Navigate to Dashboard and confirm live mesh summary renders
    await page.getByRole("button", { name: "Dashboard" }).click()
    await expect(page.getByRole("banner")).toContainText("Dashboard")
    await expect(page.getByText("3/3 online")).toBeVisible()

    const calls = await getRecordedCalls(page)
    expect(calls.some((c) => c.cmd === "discover")).toBe(true)
    expect(calls.some((c) => c.cmd === "connect")).toBe(true)
    expect(errors).toEqual([])
  })
})
