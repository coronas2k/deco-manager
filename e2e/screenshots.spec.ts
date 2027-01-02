import type { Page } from "@playwright/test"
import type { SavedLoginView } from "../src/bindings/SavedLoginView.ts"
import type { UiFoundDeco } from "../src/bindings/UiFoundDeco.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { away, client, expect, LOGIN, open, PULLED_AT, recordedSnapshot, settings, signedOut, test } from "./fixtures.ts"
import { bigHome, main, show } from "./pages.ts"
import { openWeb, setGone } from "./web.ts"

// The list with the content of each image: docs/specifications/ui/06-accessibility-and-testing.md.

type Shot = {
  name: string
  size?: [number, number]
  touch?: boolean
  snapshot?: UiSnapshot
  login?: SavedLoginView | null
  found?: UiFoundDeco[]
  answers?: Record<string, unknown>
  /** What to do before the picture. */
  act?: (page: Page) => Promise<unknown>
}

const press = (name: string | RegExp) => (page: Page) => main(page).getByRole("button", { name }).first().click()
const all =
  (...steps: ((page: Page) => Promise<unknown>)[]) =>
  async (page: Page) => {
    for (const step of steps) await step(page)
  }
const to = (name: Parameters<typeof show>[1]) => (page: Page) => show(page, name)
const findFor = (text: string) => async (page: Page) => {
  await page.getByRole("button", { name: "Find anything" }).click()
  await page.getByRole("dialog", { name: "Find anything" }).getByRole("combobox").fill(text)
  // The number of hits is announced when the typing has stopped.
  await page.clock.runFor(600)
}

const PHONE = { size: [390, 844] as [number, number], touch: true }
const recorded = recordedSnapshot()
const many = bigHome(5, 61)
/** One Deco with 26 busy devices among 120. */
const long = (() => {
  const home = bigHome(4, 120)
  const busy = { unit_mac: home.units[0].mac, online: true }
  return { ...home, clients: home.clients.map((it, i) => (i < 26 ? { ...it, ...busy, down_kbps: 9000 - i * 300, up_kbps: 400 } : { ...it, down_kbps: 0, up_kbps: 0 })) }
})()
/** As a real Deco in this mode reports it. */
const accessPoint = recordedSnapshot({ mode: "AP", wan: "Dynamic IP", gateway: "", dns: "" })
const decoOffline = recordedSnapshot({
  units: recorded.units.map((it, i) => (i === recorded.units.length - 1 ? { ...it, online: false, down_kbps: null, up_kbps: null } : it)),
  clients: recorded.clients.map((it) => (it.unit_mac === recorded.units.at(-1)?.mac ? { ...it, online: false } : it)),
})
const noDeco = recordedSnapshot({
  clients: [
    client({ mac: "02-00-00-00-00-01", name: "Washing machine in the room behind the garage, second floor", unit_mac: "", down_kbps: 1200 }),
    client({ mac: "02-00-00-00-00-02", name: "هاتف العائلة", kind: "phone", unit_mac: "gone", down_kbps: 300 }),
    ...recorded.clients,
  ],
})
const failed = { status: "failed", error: "The Deco did not answer." }
const refused = {
  ...signedOut(),
  ...failed,
  log: [
    { when: `${PULLED_AT - 20}`, endpoint: "discover", ok: true, note: "1 Deco" },
    { when: `${PULLED_AT - 9}`, endpoint: "ssh 192.168.68.1:20001", ok: false, note: "no answer after 10000 ms" },
  ],
} as UiSnapshot
const identity = away({
  state: "host_key_changed",
  old_fingerprint: "SHA256:uNiVztksCsDhcc0u9e8BrpJYjV2p6gyLWsZsGuo8Qnc",
  new_fingerprint: "SHA256:p2QAMXNIC1TJYWeIOttrVc98eGv9Lq0Zk2bJpqS7dFs",
})
const nothingRead = { pulled_at_unix: null }
const found = [
  { ip: "192.168.68.1", model: "X55Pro" },
  { ip: "192.168.68.57", model: "" },
]
/** Connected, but the router reported nothing. */
const noAnswer: UiSnapshot = { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT }
const unclear = settings({}, {
  setting: "upnp",
  on: false,
  since_ms: 1,
  stage: "unclear",
  text: "The Deco did not answer after the change.",
  before: '{\n  "enable": true\n}',
  wanted: '{\n  "enable": false\n}',
})

const ON = { on: true, refusal: null }
const OFF = { on: false, refusal: null }
/** Everything that is not a switch of the whole network, ready to be changed. */
const changeable = (change: Parameters<typeof settings>[1] = null) => ({
  setting_state: settings({ monthly_report: { reply: "{}", on: true } }, change, {
    clients: recorded.clients.map(({ mac }) => ({
      mac,
      seen: "",
      rename_refusal: null,
      mesh: ON,
      isolated: OFF,
      priority: OFF,
      pinned: OFF,
      block_refusal: null,
    })),
    guest: { seen: "", power: OFF, time: 14400, isolated: true, limit: { on: true, down: 20000, up: 5000 }, only_while_off: null },
    mlo: { seen: "", power: ON, bands: ["band5", "band6"], choices: ["band2_4", "band5", "band6"] },
    eco: { seen: "", power: OFF },
    qos: { seen: "", refusal: null, down: 2560000, up: 1280000, down_most: 2560000, up_most: 2560000 },
    units: recorded.units.map(({ mac }) => ({ device_id: mac, mac, seen: "", place: "study", refusal: null })),
    blocked: { seen: "", refusal: null },
    reservations: { seen: "", refusal: null },
    routes: {
      seen: "",
      refusal: null,
      routes: recorded.static_routes.map(({ name, network, mask, gateway }) => ({ id: "1", name, network, mask, gateway, enable: true, refusal: null })),
    },
    app_qos: {
      seen: "",
      on: true,
      modes: ["Online gaming", "Streaming", "Work and school"].map((name, index) => ({ name, selected: index < 2, priority: String(index + 1) })),
    },
  }),
})
const changeName = async (page: Page) => {
  const change = page.getByRole("complementary").getByRole("button", { name: "Change the name" })
  await change.scrollIntoViewIfNeeded()
  await change.click()
}

const SHOTS: Shot[] = [
  { name: "network-dark" },
  { name: "network-light" },
  { name: "network-1440-dark", size: [1440, 900] },
  { name: "network-1440-light", size: [1440, 900] },
  { name: "network-860-light", size: [860, 600] },
  { name: "network-many-1120-light", size: [1120, 720], snapshot: many },
  { name: "network-many-dark", snapshot: many },
  { name: "network-long-1440-light", size: [1440, 900], snapshot: long },
  { name: "network-deco-offline-dark", snapshot: decoOffline },
  { name: "network-down-light", snapshot: recordedSnapshot({ internet: "offline" }) },
  { name: "network-highlight-light", act: press(/^5 GHz \d/) },
  { name: "network-access-point-light", size: [1120, 720], snapshot: accessPoint },
  { name: "network-no-deco-light", size: [1440, 900], snapshot: noDeco },
  { name: "network-device-1440-light", size: [1440, 900], act: press(/^Studio Tablet/) },
  { name: "network-deco-dark", act: press(/^Study/) },
  { name: "network-paused-dark", snapshot: away({ state: "paused" }) },
  { name: "network-stale-light", snapshot: recordedSnapshot({ pulled_at_unix: PULLED_AT - 120 }) },
  { name: "network-failed-light", snapshot: recordedSnapshot(failed) },
  { name: "network-partial-light", snapshot: recordedSnapshot({ sync_summary: "2 of 48 requests failed" }) },
  { name: "devices-1440-dark", size: [1440, 900], snapshot: many, act: to("Devices") },
  { name: "devices-light", act: all(to("Devices"), press("Download")) },
  { name: "devices-panel-1180-light", size: [1180, 720], act: all(to("Devices"), press(/^Studio Tablet/)) },
  {
    name: "devices-filter-dark",
    size: [1280, 800],
    snapshot: many,
    act: async (page) => {
      await show(page, "Devices")
      await press(/^Link/)(page)
      await page.getByRole("menuitemcheckbox", { name: /^5 GHz/ }).click()
      await page.keyboard.press("Escape")
      await press(/^Type/)(page)
      await page.getByRole("menuitemcheckbox", { name: /^Phone/ }).click()
    },
  },
  {
    name: "devices-filter-none-light",
    size: [1280, 800],
    act: async (page) => {
      await show(page, "Devices")
      await press(/^Status/)(page)
      await page.getByRole("menuitemcheckbox", { name: /^Offline/ }).click()
      await page.keyboard.press("Escape")
      await press(/^Link/)(page)
      await page.getByRole("menuitemcheckbox", { name: / 0$/ }).first().click()
      await page.keyboard.press("Escape")
    },
  },
  { name: "find-dark", act: findFor("st") },
  { name: "find-nothing-light", act: findFor("no such thing") },
  { name: "settings-dark", size: [960, 2600], act: to("Settings") },
  { name: "settings-light", act: to("Settings") },
  { name: "settings-access-point-dark", size: [960, 2400], snapshot: accessPoint, act: to("Settings") },
  {
    name: "settings-question-light",
    act: async (page) => {
      await show(page, "Settings")
      await main(page).getByRole("switch", { name: "Fast roaming" }).click()
    },
  },
  {
    name: "settings-unclear-dark",
    answers: { setting_state: unclear },
    act: async (page) => {
      await show(page, "Settings")
      await main(page).getByText("UPnP", { exact: true }).scrollIntoViewIfNeeded()
    },
  },
  { name: "settings-list-dark", act: all(to("Settings"), press(/^Port forwarding/)) },
  {
    name: "settings-reservations-light",
    answers: changeable({ kind: "reservation_add" }),
    act: all(to("Settings"), press(/^Address reservations/), press(/^Change /)),
  },
  { name: "settings-routes-dark", size: [1180, 720], answers: changeable(), act: all(to("Settings"), press(/^Static routes/), press("Add a route")) },
  {
    name: "settings-apps-light",
    snapshot: recordedSnapshot({ dpi_qos: "On, 2 modes" }),
    answers: changeable(),
    act: all(to("Settings"), press(/^DPI/)),
  },
  {
    name: "settings-unclear-device-light",
    answers: changeable({ kind: "client_name", target: recorded.clients[0].mac, stage: "unclear", text: "The Deco still has the old setting.", before: "{}", wanted: "{}" }),
    act: to("Settings"),
  },
  {
    name: "settings-changes-dark",
    size: [960, 2900],
    snapshot: recordedSnapshot({ eco_mode: "Off" }),
    answers: changeable(),
    act: async (page) => {
      await show(page, "Settings")
      await main(page).getByRole("button", { name: "Change the QoS bandwidth" }).click()
    },
  },
  {
    name: "settings-guest-question-light",
    answers: changeable(),
    act: async (page) => {
      await show(page, "Settings")
      await main(page).getByRole("switch", { name: "Guest network" }).click()
    },
  },
  {
    name: "devices-block-dark",
    size: [1180, 1000],
    answers: changeable(),
    act: async (page) => {
      await show(page, "Devices")
      await press(/^Studio Tablet/)(page)
      await page.getByRole("button", { name: "Block Studio Tablet" }).click()
    },
  },
  {
    name: "phone-eco-word-light",
    ...PHONE,
    snapshot: recordedSnapshot({ eco_mode: "Off" }),
    answers: changeable(),
    act: async (page) => {
      await show(page, "Settings")
      await main(page).getByRole("switch", { name: "ECO mode" }).click()
    },
  },
  { name: "devices-change-light", size: [1180, 900], answers: changeable(), act: all(to("Devices"), press(/^Studio Tablet/), changeName) },
  { name: "network-deco-change-dark", size: [1180, 900], answers: changeable(), act: press(/^Study/) },
  { name: "messages-dark", act: to("Messages") },
  { name: "about-dark", act: all(to("Settings"), press(/^About Deco/)) },
  {
    name: "settings-log-light",
    snapshot: recordedSnapshot({ sync_summary: "2 of 48 requests failed" }),
    act: (page) => page.getByRole("button", { name: "View log" }).click(),
  },
  { name: "sign-in-log-dark", snapshot: refused, act: press(/^Log$/) },
  { name: "connection-panel-light", size: [1180, 720], act: (page) => page.getByTestId("connection-status").click() },
  { name: "sign-in-dark", snapshot: signedOut(), login: null },
  { name: "sign-in-light", snapshot: signedOut(), login: null },
  { name: "sign-in-list-dark", snapshot: signedOut(), login: null, found, act: (page) => page.getByRole("button", { name: "Toggle suggestions" }).click() },
  { name: "sign-in-failed-light", snapshot: { ...signedOut(), ...failed } },
  { name: "sign-in-locked-dark", snapshot: away({ state: "locked" }) },
  { name: "sign-in-paused-dark", snapshot: away({ state: "paused" }, nothingRead) },
  { name: "sign-in-waiting-dark", snapshot: away({ state: "waiting", retry_at_unix: PULLED_AT + 47 }, nothingRead) },
  { name: "sign-in-unreachable-light", snapshot: away({ state: "unreachable" }, nothingRead) },
  { name: "sign-in-unsupported-dark", snapshot: away({ state: "unsupported" }) },
  { name: "sign-in-identity-dark", snapshot: identity },
  { name: "sign-in-trust-light", snapshot: identity, act: press("Trust this Deco") },
  { name: "loading-dark", snapshot: { ...signedOut(), status: "connecting" } },
  { name: "not-reported-dark", size: [960, 2400], snapshot: noAnswer, act: to("Settings") },
  { name: "phone-network-dark", ...PHONE },
  { name: "phone-network-light", ...PHONE },
  { name: "phone-network-320-light", size: [320, 568], touch: true, snapshot: accessPoint },
  { name: "phone-devices-light", ...PHONE, act: to("Devices") },
  {
    name: "phone-devices-320-dark",
    size: [320, 568],
    touch: true,
    act: async (page) => {
      await show(page, "Devices")
      await press(/^Sort/)(page)
      await page.getByRole("menuitemradio", { name: "Upload" }).click()
    },
  },
  { name: "phone-devices-sheet-light", ...PHONE, act: all(to("Devices"), press(/^Type/)) },
  { name: "phone-device-dark", ...PHONE, act: all(to("Devices"), press(/^Studio Tablet/)) },
  { name: "phone-device-change-dark", ...PHONE, answers: changeable(), act: all(to("Devices"), press(/^Studio Tablet/), changeName) },
  { name: "phone-find-light", ...PHONE, act: findFor("st") },
  { name: "phone-settings-light", ...PHONE, act: to("Settings") },
  {
    name: "phone-log-dark",
    ...PHONE,
    act: async (page) => {
      await show(page, "Settings")
      await main(page).getByRole("navigation").getByRole("button", { name: "Log" }).click()
    },
  },
  { name: "phone-sign-in-light", ...PHONE, snapshot: signedOut(), login: null },
  { name: "phone-forget-dark", ...PHONE, snapshot: signedOut(), act: press("Forget saved login") },
  { name: "phone-landscape-dark", size: [844, 390], touch: true },
  { name: "tablet-network-light", size: [768, 1024], touch: true },
]

/** The name ends with the theme. */
const themeOf = (name: string) => (name.endsWith("-dark") ? "dark" : "light")

async function picture(page: Page, name: string): Promise<void> {
  // No row may look hovered.
  await page.mouse.move(0, 0)
  await page.evaluate(() => document.fonts.ready)
  await expect(page).toHaveScreenshot(`${name}.png`)
}

for (const { name, size = [960, 640], touch = false, snapshot = recorded, login = LOGIN, found, answers, act } of SHOTS) {
  test.describe(() => {
    test.use({ viewport: { width: size[0], height: size[1] }, hasTouch: touch, isMobile: touch })

    test(name, async ({ page }) => {
      await open(page, { snapshot, login, found, answers, appearance: themeOf(name) })
      await act?.(page)
      await picture(page, name)
    })
  })
}

// What looks different in a browser.
for (const { name, snapshot, gone } of [
  { name: "web-sign-in-light", snapshot: signedOut(), gone: false },
  { name: "web-server-gone-light", snapshot: recorded, gone: true },
  { name: "web-server-gone-empty-dark", snapshot: signedOut(), gone: true },
]) {
  test.describe(() => {
    test.use({ viewport: { width: 960, height: 640 } })

    test(name, async ({ page }) => {
      await openWeb(page, { snapshot, login: null, appearance: themeOf(name) })
      await expect(main(page).getByRole("heading", { level: 1 })).toBeVisible()
      if (gone) {
        await setGone(page, true)
        await page.clock.runFor(4000)
        await expect(page.getByText("This page tries again by itself.")).toBeVisible()
      }
      await picture(page, name)
    })
  })
}
