import type { Page } from "@playwright/test"
import type { ClientState } from "../src/bindings/ClientState.ts"
import type { SettingChange } from "../src/bindings/SettingChange.ts"
import type { SettingsState } from "../src/bindings/SettingsState.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { calls, connected, emit, expect, expectAccessible, recordedSnapshot, sent, settings, test } from "./fixtures.ts"
import { main, panel, show, sideways, smallTargets, title } from "./pages.ts"

const DESK = recordedSnapshot().clients.find((it) => it.name === "Workstation ETH")!
const [UNIT] = recordedSnapshot().units
const NO_OFFER = { on: null, refusal: null }

const desk = (changes: Partial<ClientState> = {}): Partial<SettingsState> => ({
  clients: [
    {
      mac: DESK.mac,
      seen: "desk-seen",
      rename_refusal: null,
      mesh: { on: true, refusal: null },
      isolated: NO_OFFER,
      priority: NO_OFFER,
      pinned: NO_OFFER,
      block_refusal: null,
      ...changes,
    },
  ],
})
const deco = (place: string | null, refusal: string | null = null): Partial<SettingsState> => ({
  units: [{ device_id: "UNIT-1", mac: UNIT.mac, seen: "unit-seen", place, refusal }],
})
const ROUTE = { id: "7", name: "Lab Subnet", network: "10.20.0.0", mask: "255.255.255.0", gateway: "192.168.68.254", enable: true, refusal: null }
const LISTS: Partial<SettingsState> = {
  blocked: { seen: "blocked-seen", refusal: null },
  reservations: { seen: "reserved-seen", refusal: null },
  routes: { seen: "routes-seen", refusal: null, routes: [ROUTE] },
}

const OFF = { on: false, refusal: null }
const ON = { on: true, refusal: null }
/** The networks and the line, all off but the line. */
const HOME = {
  guest: { seen: "guest-seen", power: OFF, time: -1, isolated: true, limit: { on: false, down: -1, up: -1 }, only_while_off: null },
  mlo: { seen: "mlo-seen", power: OFF, bands: ["band5", "band6"], choices: ["band2_4", "band5", "band6"] },
  eco: { seen: "eco-seen", power: OFF },
  qos: { seen: "qos-seen", refusal: null, down: 102400, up: 51200, down_most: 2048000, up_most: 1024000 },
} satisfies Partial<SettingsState>

const start = (page: Page, more: Partial<SettingsState>, change: Partial<SettingChange> | null = null, refuse?: Record<string, string>, changes: Partial<UiSnapshot> = {}) =>
  connected(page, changes, { answers: { setting_state: settings({}, change, more) }, refuse })
const become = (page: Page, more: Partial<SettingsState>, change: Partial<SettingChange> | null) =>
  page.evaluate((it) => void (window.__ANSWERS__.setting_state = it), settings({}, change, more))
const openDesk = async (page: Page) => {
  await show(page, "Devices")
  await main(page).getByRole("button", { name: DESK.name }).first().click()
  await expect(panel(page)).toBeVisible()
}
const openList = async (page: Page, name: string) => {
  await show(page, "Settings")
  await main(page).getByRole("button", { name: new RegExp(`^${name} `) }).click()
  await expect(title(page)).toHaveText(name)
}
/** What `apply_change` got: the action, and what the page had seen. */
const requests = async (page: Page) => (await sent(page, "apply_change")).map((it) => (it as { request: unknown }).request)

test.describe("a device", () => {
  test.use({ viewport: { width: 1180, height: 760 } })

  test("gets another name, and the form closes", async ({ page }) => {
    await start(page, desk())
    await openDesk(page)
    await panel(page).getByRole("button", { name: "Change the name" }).click()
    const field = panel(page).getByRole("textbox", { name: "Name" })
    await expect(field).toBeFocused()
    await expect(field).toHaveValue(DESK.name)
    await expectAccessible(page)
    // A refresh in between does not touch what was typed.
    await field.fill("Desk <b>1</b>")
    await emit(page, recordedSnapshot())
    await expect(field).toHaveValue("Desk <b>1</b>")
    await become(page, desk(), { kind: "client_name", target: DESK.mac })
    await field.press("Enter")
    await expect(field).toHaveCount(0)
    await expect(panel(page).getByText("Confirmed by the Deco")).toBeVisible()
    await expect(panel(page).getByRole("button", { name: "Change the name" })).toBeFocused()
    expect(await requests(page)).toEqual([{ action: { kind: "client_rename", mac: DESK.mac, name: "Desk <b>1</b>" }, seen: "desk-seen" }])
  })

  test("keeps the form open when the name was not taken, and Escape closes it", async ({ page }) => {
    const why = "A name has 1 to 64 letters."
    await start(page, desk(), null, { apply_change: why })
    await openDesk(page)
    await panel(page).getByRole("button", { name: "Change the name" }).click()
    await panel(page).getByRole("textbox", { name: "Name" }).fill("")
    await panel(page).getByRole("button", { name: "Save" }).click()
    await expect(panel(page).getByText(why)).toBeVisible()
    await expect(panel(page).getByRole("textbox", { name: "Name" })).toHaveValue("")
    await page.keyboard.press("Escape")
    await expect(panel(page).getByRole("textbox")).toHaveCount(0)
    await expect(panel(page)).toBeVisible()
    expect(await calls(page, "apply_change")).toBe(1)
  })

  test("has a switch for mesh steering, and says why not", async ({ page }) => {
    await start(page, desk())
    await openDesk(page)
    const mesh = panel(page).getByRole("switch", { name: "Mesh steering" })
    await become(page, desk({ mesh: { on: false, refusal: null } }), { kind: "client_mesh", target: DESK.mac })
    await mesh.click()
    await expect(mesh).not.toBeChecked()
    await expect(panel(page).getByText("Off, confirmed by the Deco")).toBeVisible()
    expect(await requests(page)).toEqual([{ action: { kind: "client_mesh", mac: DESK.mac, enabled: false }, seen: "desk-seen" }])

    const refusal = "The device has high priority at the moment."
    await become(page, desk({ rename_refusal: refusal, mesh: { on: null, refusal } }), null)
    await emit(page, recordedSnapshot())
    await expect(mesh).toHaveCount(0)
    await expect(panel(page).getByRole("button", { name: "Change the name" })).toHaveCount(0)
    await expect(panel(page).getByText(refusal)).toHaveCount(2)
    // An offline device does not tell it, so there is no row.
    await become(page, desk({ mesh: NO_OFFER }), null)
    await emit(page, recordedSnapshot())
    await expect(panel(page)).not.toContainText("Mesh steering")
  })

  test("is blocked only after a question, and says where it comes back", async ({ page }) => {
    await start(page, desk())
    await openDesk(page)
    const block = panel(page).getByRole("button", { name: `Block ${DESK.name}` })
    await block.click()
    const question = panel(page).getByRole("group", { name: /will immediately lose access to your network/ })
    await expect(question.getByRole("button", { name: "Keep it" })).toBeFocused()
    await expectAccessible(page)
    await question.getByRole("button", { name: "Keep it" }).click()
    await expect(block).toBeFocused()
    expect(await calls(page, "apply_change")).toBe(0)
    await block.click()
    await question.getByRole("button", { name: "Block it" }).click()
    await expect.poll(() => requests(page)).toEqual([{ action: { kind: "client_block", mac: DESK.mac }, seen: "desk-seen" }])

    const entry = { ...recordedSnapshot().blocked_clients[0], mac: DESK.mac, name: DESK.name }
    await emit(page, recordedSnapshot({ blocked_clients: [entry] }))
    await expect(panel(page).getByText("You can let it in again in Settings, Blocked devices.")).toBeVisible()
    await expect(block).toHaveCount(0)
    // A device that has to stay, such as the one that shows this page.
    const refusal = "This is the device that you use now."
    await become(page, desk({ block_refusal: refusal }), null)
    await emit(page, recordedSnapshot())
    await expect(panel(page).getByText(refusal)).toBeVisible()
    await expect(block).toHaveCount(0)
  })

  test("is isolated after a question, and comes first with one press", async ({ page }) => {
    await start(page, desk({ isolated: OFF, priority: OFF }))
    await openDesk(page)
    await panel(page).getByRole("switch", { name: "High priority" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(1)
    await panel(page).getByRole("switch", { name: "Client isolation" }).click()
    await expect(panel(page).getByRole("group", { name: /lose access to everything on your local network/ })).toBeVisible()
    expect(await calls(page, "apply_change")).toBe(1)
    await panel(page).getByRole("button", { name: "Turn on client isolation" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(2)
    await become(page, desk({ isolated: ON, priority: ON }), null)
    await emit(page, recordedSnapshot())
    // It only gives something back.
    await panel(page).getByRole("switch", { name: "Client isolation" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(3)
    const mac = DESK.mac
    expect((await requests(page)).map((it) => (it as { action: unknown }).action)).toEqual([
      { kind: "client_priority", mac, enabled: true },
      { kind: "client_isolate", mac, enabled: true },
      { kind: "client_isolate", mac, enabled: false },
    ])
  })

  test("is tied to its Deco only with a word", async ({ page }) => {
    const refuse = { apply_change: "Type the word as it is shown." }
    await start(page, desk({ pinned: OFF }), null, refuse)
    await openDesk(page)
    const pinned = panel(page).getByRole("switch", { name: "Fixed Deco and band" })
    await pinned.click()
    const word = panel(page).getByRole("textbox", { name: "Type PIN to confirm" })
    await expect(word).toBeFocused()
    await expectAccessible(page)
    await word.fill("pun")
    await word.press("Enter")
    // The form stays open with the reason, and the switch has not moved.
    await expect(panel(page).getByText(refuse.apply_change)).toBeVisible()
    await expect(word).toHaveValue("pun")
    await expect(pinned).not.toBeChecked()
    await page.keyboard.press("Escape")
    await expect(word).toHaveCount(0)
    await expect(pinned).toBeFocused()

    await become(page, desk({ pinned: ON }), null)
    await emit(page, recordedSnapshot())
    await pinned.click()
    await expect(panel(page).getByRole("textbox")).toHaveCount(0)
    await panel(page).getByRole("button", { name: "Turn off fixed Deco and band" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(2)
    const mac = DESK.mac
    expect(await requests(page)).toEqual([
      { action: { kind: "client_link_priority", mac, pin_current: true, confirm_word: "pun" }, seen: "desk-seen" },
      { action: { kind: "client_link_priority", mac, pin_current: false, confirm_word: null }, seen: "desk-seen" },
    ])
  })

  test("with an unclear change holds back everything, and can be cleared here and in Settings", async ({ page }) => {
    const unclear = { kind: "client_mesh", target: DESK.mac, stage: "unclear", text: "The Deco still has the old setting.", before: "{}", wanted: "{}", since_ms: 9 } as const
    await start(page, { ...desk(), ...LISTS }, unclear)
    await openDesk(page)
    await expect(panel(page).getByText(unclear.text)).toBeVisible()
    await expect(panel(page).getByRole("button", { name: "Change the name" })).toBeDisabled()
    await expect(panel(page).getByText("Waits for the result of the last change: Mesh steering of a device.")).toHaveCount(2)
    await expectAccessible(page)

    await show(page, "Settings")
    await expect(main(page).getByText("Mesh steering of a device", { exact: true })).toBeVisible()
    await expect(page.getByRole("switch", { name: "UPnP" })).toBeDisabled()
    await become(page, desk(), null)
    await main(page).getByRole("button", { name: "I have checked it" }).click()
    expect(await sent(page, "clear_change")).toEqual([{ sinceMs: 9 }])
    await expect(main(page).getByText("Mesh steering of a device", { exact: true })).toHaveCount(0)
    await expect(page.getByRole("switch", { name: "UPnP" })).toBeEnabled()
    expect(await calls(page, "apply_change")).toBe(0)
  })
})

test("a Deco gets another place, unless it has a name of its own", async ({ page }) => {
  await page.setViewportSize({ width: 1180, height: 760 })
  await start(page, deco("office"))
  await main(page).locator('[data-opener^="deco:"]').first().click()
  await panel(page).getByRole("button", { name: "Location: Office" }).click()
  await expect(page.getByRole("menuitemradio")).toHaveCount(10)
  await become(page, deco("living_room"), { kind: "unit_location", target: "UNIT-1" })
  await page.getByRole("menuitemradio", { name: "Living room" }).click()
  await expect(panel(page).getByRole("button", { name: "Location: Living room" })).toBeVisible()
  expect(await requests(page)).toEqual([{ action: { kind: "unit_location", device_id: "UNIT-1", preset: "living_room" }, seen: "unit-seen" }])
  await become(page, deco(null, "This Deco has a name of your own."), null)
  await emit(page, recordedSnapshot())
  await expect(panel(page).getByText("This Deco has a name of your own.")).toBeVisible()
  await expect(panel(page).getByRole("button", { name: /^Location/ })).toHaveCount(0)
})

test.describe("lists", () => {
  test.use({ viewport: { width: 1180, height: 760 } })

  test("a reservation is added, changed and removed", async ({ page }) => {
    await start(page, LISTS)
    await openList(page, "Address reservations")
    await expectAccessible(page)
    await main(page).getByRole("button", { name: "Reserve an address" }).click()
    await main(page).getByRole("textbox", { name: "MAC address" }).fill("02-00-00-00-00-09")
    await main(page).getByRole("textbox", { name: "IP address" }).fill("192.168.68.90")
    await expectAccessible(page)
    await become(page, LISTS, { kind: "reservation_add" })
    await main(page).getByRole("button", { name: "Save" }).click()
    await expect(main(page).getByText("Confirmed by the Deco")).toBeVisible()
    await expect(main(page).getByRole("button", { name: "Reserve an address" })).toBeFocused()

    await main(page).getByRole("button", { name: "Change Workstation ETH" }).click()
    await expect(main(page).getByRole("textbox")).toHaveValue("192.168.68.81")
    await main(page).getByRole("textbox").fill("192.168.68.82")
    await main(page).getByRole("button", { name: "Save" }).click()
    await expect(main(page).getByRole("button", { name: "Change Workstation ETH" })).toBeFocused()
    await main(page).getByRole("button", { name: "Remove Workstation ETH" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(3)
    const mac = DESK.mac
    expect(await requests(page)).toEqual([
      { action: { kind: "reservation_add", mac: "02-00-00-00-00-09", ip: "192.168.68.90" }, seen: "reserved-seen" },
      { action: { kind: "reservation_edit", mac, old_ip: "192.168.68.81", new_ip: "192.168.68.82" }, seen: "reserved-seen" },
      { action: { kind: "reservation_remove", mac }, seen: "reserved-seen" },
    ])
  })

  test("a route is added, changed, turned off and removed", async ({ page }) => {
    await start(page, LISTS)
    await openList(page, "Static routes")
    await main(page).getByRole("button", { name: "Add a route" }).click()
    const values = { Name: "Shed", Network: "10.30.0.0", Mask: "255.255.0.0", Gateway: "192.168.68.9" }
    for (const [name, value] of Object.entries(values)) await main(page).getByRole("textbox", { name }).fill(value)
    await main(page).getByRole("button", { name: "Save" }).click()
    await expect(main(page).getByRole("textbox")).toHaveCount(0)
    await main(page).getByRole("button", { name: "Change Lab Subnet" }).click()
    await main(page).getByRole("textbox", { name: "Gateway" }).fill("192.168.68.10")
    await main(page).getByRole("button", { name: "Save" }).click()
    await expect(main(page).getByRole("textbox")).toHaveCount(0)
    await main(page).getByRole("button", { name: "Turn off Lab Subnet" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(3)
    await main(page).getByRole("button", { name: "Remove Lab Subnet" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(4)
    const { refusal: _, ...route } = ROUTE
    expect(await requests(page)).toEqual([
      { action: { kind: "static_route_add", name: "Shed", network: "10.30.0.0", mask: "255.255.0.0", gateway: "192.168.68.9" }, seen: "routes-seen" },
      { action: { kind: "static_route_edit", ...route, gateway: "192.168.68.10" }, seen: "routes-seen" },
      { action: { kind: "static_route_edit", ...route, enable: false }, seen: "routes-seen" },
      { action: { kind: "static_route_remove", id: "7" }, seen: "routes-seen" },
    ])
  })

  test("a form that the app does not know has no buttons, and neither has old data", async ({ page }) => {
    const refusal = "The Deco describes this setting in a way this app does not know."
    await start(page, { ...LISTS, routes: { seen: "", refusal, routes: [] } })
    await openList(page, "Static routes")
    await expect(main(page).getByText(refusal)).toBeVisible()
    await expect(main(page).getByRole("button")).toHaveText(["Back"])
    await page.getByRole("button", { name: "Back to Settings" }).click()
    await main(page).getByRole("button", { name: /^Blocked devices / }).click()
    await expect(main(page).getByRole("button", { name: /^Unblock / })).toBeVisible()
    const paused = recordedSnapshot()
    await emit(page, { ...paused, connection: { ...paused.connection, state: "paused" }, status: "disconnected" })
    await expect(main(page).getByRole("button", { name: /^Unblock / })).toHaveCount(0)
  })

  test("a blocked device comes back with one press", async ({ page }) => {
    await start(page, LISTS)
    await openList(page, "Blocked devices")
    await main(page).getByRole("button", { name: /^Unblock / }).click()
    const [{ mac }] = recordedSnapshot().blocked_clients
    expect(await requests(page)).toEqual([{ action: { kind: "client_unblock", mac }, seen: "blocked-seen" }])
  })

  test("the first entry of an empty list can be added", async ({ page }) => {
    await start(page, LISTS, null, undefined, { reservations: [] })
    await openList(page, "Address reservations")
    await expect(main(page).getByRole("button", { name: "Reserve an address" })).toBeVisible()
  })
})

test("apps change places, and go off together", async ({ page }) => {
  const modes = [
    { name: "Online gaming", selected: true, priority: "1" },
    { name: "Streaming", selected: false, priority: "2" },
  ]
  const more = { app_qos: { seen: "apps-seen", on: true, modes } }
  await start(page, more, null, undefined, { dpi_qos: "On" })
  await openList(page, "DPI / AI-QoS")
  await expectAccessible(page)
  await main(page).getByRole("switch", { name: "Streaming" }).click()
  await expect.poll(() => calls(page, "apply_change")).toBe(1)
  await main(page).getByRole("button", { name: "Priority of Streaming: Priority 2" }).click()
  await page.getByRole("menuitemradio", { name: "Priority 1" }).click()
  await expect.poll(() => calls(page, "apply_change")).toBe(2)
  await main(page).getByRole("button", { name: "Turn off DPI / AI-QoS" }).click()
  await expect.poll(() => calls(page, "apply_change")).toBe(3)
  const action = (...[one, two]: [boolean, string][]) => ({
    kind: "app_qos_modes",
    modes: [one, two].map(([selected, priority]) => ({ selected, priority })),
  })
  expect(await requests(page)).toEqual([
    { action: action([true, "1"], [true, "2"]), seen: "apps-seen" },
    { action: action([true, "2"], [false, "1"]), seen: "apps-seen" },
    { action: { kind: "app_qos_disable" }, seen: "apps-seen" },
  ])
})

test.describe("networks and the line", () => {
  test.use({ viewport: { width: 1180, height: 760 } })

  const actions = async (page: Page) => (await requests(page)).map((it) => (it as { action: unknown }).action)
  const warning = (page: Page) => main(page).getByRole("group", { name: /Wi-Fi drops/ })

  test("guests come, for a while, after a warning", async ({ page }) => {
    await start(page, HOME)
    await show(page, "Settings")
    // The switch says "Off" already.
    await expect(main(page).getByText("Home Mesh_Guest", { exact: true })).toBeVisible()
    await page.getByRole("switch", { name: "Guest network" }).click()
    await expect(warning(page)).toContainText("10 to 30 seconds for every wireless device, also this computer")
    await expectAccessible(page)
    expect(await calls(page, "apply_change")).toBe(0)
    await main(page).getByRole("button", { name: "Turn on guest network" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(1)

    await main(page).getByRole("button", { name: "Guest time limit: No limit" }).click()
    await page.getByRole("menuitemradio", { name: "4 hours" }).click()
    await expect(warning(page)).toBeVisible()
    await expect(page.getByRole("button", { name: "Keep No limit" })).toBeFocused()
    expect(await calls(page, "apply_change")).toBe(1)
    await main(page).getByRole("button", { name: "Change to 4 hours" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(2)

    await main(page).getByRole("switch", { name: "Guest isolation" }).click()
    await main(page).getByRole("button", { name: "Turn off guest isolation" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(3)

    await main(page).getByRole("button", { name: "Change the guest speed limit" }).click()
    await main(page).getByRole("textbox", { name: "Download in Mbps" }).fill("20")
    await main(page).getByRole("textbox", { name: "Upload in Mbps" }).fill("5,5")
    await main(page).getByRole("button", { name: "Save" }).click()
    await expect.poll(() => calls(page, "apply_change")).toBe(4)
    expect(await actions(page)).toEqual([
      { kind: "guest_enable", enabled: true },
      { kind: "guest_duration", seconds: 14400 },
      { kind: "guest_isolation", enabled: false },
      { kind: "guest_bandwidth", enable: true, downstream_kbps: 20000, upstream_kbps: 5500 },
    ])
  })

  test("some of it waits until the guests are gone", async ({ page }) => {
    const wait = "This can only be changed while the guest network is off."
    const guest = { ...HOME.guest, power: ON, only_while_off: wait }
    await start(page, { ...HOME, guest })
    await show(page, "Settings")
    await expect(page.getByRole("switch", { name: "Guest network" })).toBeChecked()
    await expect(main(page).getByText(wait)).toHaveCount(2)
    await expect(page.getByRole("switch", { name: "Guest isolation" })).toHaveCount(0)
    await expect(main(page).getByRole("button", { name: "Change the guest speed limit" })).toHaveCount(0)
    await expect(main(page).getByRole("button", { name: /^Guest time limit/ })).toBeVisible()
    // What the Deco does not tell has no row, and a 6 GHz network that is not clear has no control.
    const refusal = "This Deco does not tell whether its guest network on 6 GHz belongs to the others."
    await become(page, { guest: { ...HOME.guest, power: { on: null, refusal }, time: null, isolated: null, limit: null } }, null)
    await emit(page, recordedSnapshot())
    await expect(main(page).getByText(refusal)).toBeVisible()
    await expect(main(page)).not.toContainText("Guest time limit")
    await expect(page.getByRole("switch", { name: "Guest network" })).toHaveCount(0)
  })

  test("multi-link keeps its bands, and gets others", async ({ page }) => {
    await start(page, HOME)
    await show(page, "Settings")
    const mlo = page.getByRole("switch", { name: "Multi-link (MLO)" })
    await expect(main(page).getByRole("button", { name: /^Multi-link bands/ })).toHaveCount(0)
    await mlo.click()
    await become(page, { ...HOME, mlo: { ...HOME.mlo, power: ON } }, null)
    await main(page).getByRole("button", { name: "Turn on multi-link (MLO)" }).click()
    await expect(mlo).toBeChecked()
    await main(page).getByRole("button", { name: "Multi-link bands: 5 GHz + 6 GHz" }).click()
    await expect(page.getByRole("menuitemradio")).toHaveCount(4)
    await page.getByRole("menuitemradio", { name: "2.4 GHz + 6 GHz" }).click()
    await main(page).getByRole("button", { name: "Change to 2.4 GHz + 6 GHz" }).click()
    await expect.poll(() => requests(page)).toEqual([
      { action: { kind: "mlo_update", enabled: true, bands: ["band5", "band6"] }, seen: "mlo-seen" },
      { action: { kind: "mlo_update", enabled: true, bands: ["band2_4", "band6"] }, seen: "mlo-seen" },
    ])
  })

  test("ECO mode and the rates of the line need a word", async ({ page }) => {
    await start(page, HOME, null, undefined, { eco_mode: "Off" })
    await show(page, "Settings")
    await page.getByRole("switch", { name: "ECO mode" }).click()
    const eco = main(page).getByRole("form", { name: "Turn on ECO mode" })
    await expect(eco).toContainText("15 to 30 seconds")
    await eco.getByRole("textbox", { name: "Type ECO to confirm" }).fill("eco")
    await eco.getByRole("button", { name: "Turn on" }).click()
    await expect(eco).toHaveCount(0)

    await main(page).getByRole("button", { name: "Change the QoS bandwidth" }).click()
    const qos = main(page).getByRole("form", { name: "Change the QoS bandwidth" })
    await expect(qos).toContainText("At most 2000 Mbps down and 1000 Mbps up.")
    await expect(qos.getByRole("textbox", { name: "Download in Mbps" })).toHaveValue("100")
    await expectAccessible(page)
    await qos.getByRole("textbox", { name: "Download in Mbps" }).fill("250")
    await qos.getByRole("textbox", { name: "Type QOS to confirm" }).fill("QOS")
    await qos.getByRole("button", { name: "Save" }).click()
    await expect(qos).toHaveCount(0)
    expect(await requests(page)).toEqual([
      { action: { kind: "eco_mode", enabled: true, confirm_word: "eco" }, seen: "eco-seen" },
      { action: { kind: "qos_bandwidth", downstream_kbps: 256000, upstream_kbps: 51200, confirm_word: "QOS" }, seen: "qos-seen" },
    ])
  })

  test("a main network that is not as before is told where the change was, and holds back the rest", async ({ page }) => {
    const text = "Your main Wi-Fi network is not on or off as it was before the change."
    await start(page, HOME, { kind: "guest_power", stage: "unclear", text, before: "{}", wanted: "{}", since_ms: 7 })
    await show(page, "Settings")
    await expect(main(page).getByText(text)).toHaveCount(1)
    await expect(page.getByRole("switch", { name: "Multi-link (MLO)" })).toBeDisabled()
    await main(page).getByRole("button", { name: "I have checked it" }).click()
    expect(await sent(page, "clear_change")).toEqual([{ sinceMs: 7 }])
    expect(await calls(page, "apply_change")).toBe(0)
  })

  test("an old page changes nothing", async ({ page }) => {
    await start(page, HOME, null, undefined, { eco_mode: "Off" })
    await show(page, "Settings")
    const paused = recordedSnapshot({ eco_mode: "Off" })
    await emit(page, { ...paused, connection: { ...paused.connection, state: "paused" }, status: "disconnected" })
    await expect(main(page).getByText("ECO mode", { exact: true })).toBeVisible()
    await expect(page.getByRole("switch")).toHaveCount(0)
    await expect(main(page).getByRole("button", { name: /^(Change the|Guest time)/ })).toHaveCount(0)
  })
})

test("turning the monthly report off asks first, turning it on does not", async ({ page }) => {
  const report = (on: boolean) => settings({ monthly_report: { reply: "{}", on, refusal: null } })
  await connected(page, { monthly_report: "On" }, { answers: { setting_state: report(true) } })
  await show(page, "Settings")
  const control = page.getByRole("switch", { name: "Monthly report" })
  await control.click()
  expect(await calls(page, "change_setting")).toBe(0)
  await expect(main(page).getByRole("group", { name: /may delete saved reports/ })).toBeVisible()
  await page.evaluate((it) => void (window.__ANSWERS__.setting_state = it), report(false))
  await main(page).getByRole("button", { name: "Turn off monthly report" }).click()
  await expect(control).not.toBeChecked()
  await control.click()
  await expect.poll(() => calls(page, "change_setting")).toBe(2)
})

for (const [width, height] of [
  [320, 568],
  [390, 844],
]) {
  test(`forms and buttons fit a finger at ${width}x${height}`, async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width, height }, hasTouch: true })
    const page = await context.newPage()
    await start(page, { ...desk({ pinned: OFF, isolated: OFF }), ...LISTS, ...HOME })
    await show(page, "Settings")
    await page.getByRole("switch", { name: "Guest network" }).tap()
    expect(await smallTargets(page)).toEqual([])
    await main(page).getByRole("button", { name: "Change the QoS bandwidth" }).tap()
    await expect(main(page).getByRole("textbox", { name: "Type QOS to confirm" })).toBeVisible()
    expect(await smallTargets(page)).toEqual([])
    await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
    await openList(page, "Static routes")
    await main(page).getByRole("button", { name: "Add a route" }).tap()
    expect(await smallTargets(page)).toEqual([])
    await expect.poll(() => sideways(page)).toBeLessThanOrEqual(0)
    await page.getByRole("button", { name: "Back to Settings" }).tap()
    await show(page, "Devices")
    await main(page).getByRole("button", { name: new RegExp(DESK.name) }).first().tap()
    await panel(page).getByRole("button", { name: "Change the name" }).tap()
    await panel(page).getByRole("textbox", { name: "Name" }).scrollIntoViewIfNeeded()
    expect(await smallTargets(page)).toEqual([])
    await context.close()
  })
}
