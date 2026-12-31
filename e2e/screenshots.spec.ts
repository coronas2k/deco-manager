import type { SavedLoginView } from "../src/bindings/SavedLoginView.ts"
import type { UiFoundDeco } from "../src/bindings/UiFoundDeco.ts"
import type { UiSnapshot } from "../src/bindings/UiSnapshot.ts"
import { away, client, expect, LOGIN, open, PULLED_AT, recordedSnapshot, signedOut, test, unit } from "./fixtures.ts"
import { main, show, title } from "./pages.ts"
import { openWeb, setGone } from "./web.ts"

type Shot = {
  name: string
  size?: [number, number]
  appearance?: string
  changes?: Partial<UiSnapshot>
  /** Instead of the recorded data with `changes`. */
  snapshot?: UiSnapshot
  login?: SavedLoginView | null
  found?: UiFoundDeco[]
  tab?: string
  screen?: string
  /** The row to choose on that screen. */
  row?: string
  /** What to search for on that screen. */
  search?: string
  /** The last button to press. */
  press?: string
  touch?: boolean
  /** The table to scroll to its right end. */
  table?: string
}

const failed = { status: "failed", error: "The Deco did not answer." }
const manyUnits = [
  unit({ mac: "0", main: true, nickname: "Main Hall" }),
  ...Array.from({ length: 9 }, (_, i) => unit({ mac: `${i + 1}`, parent_mac: `${i >> 1}`, nickname: `Deco ${i + 1}` })),
]

const withUpdate = recordedSnapshot().units.map((it) =>
  it.main ? it : { ...it, need_upgrade: true, new_version: "1.3.6 Build 26111812 Rel. 22591" },
)

const NAMES = ["Kitchen display", "هاتف العائلة", "Washing machine in the room behind the garage", "Laptop", "طابعة المكتب"]
const KINDS = ["tablet", "phone", "iot_device", "pc", "printer"]
const manyClients = Array.from({ length: 60 }, (_, i) =>
  client({
    mac: `AA-BB-CC-DD-EE-${String(i).padStart(2, "0")}`,
    name: `${NAMES[i % 5]} ${i + 1}`,
    kind: KINDS[i % 5],
    ip: `192.168.68.${i + 100}`,
    online: i % 6 !== 5,
    internet_paused: i % 7 === 3,
    enable_priority: i % 4 === 1,
    down_kbps: i * 937,
    up_kbps: i * 91,
  }),
)

const identity = away({
  state: "host_key_changed",
  old_fingerprint: "SHA256:uNiVztksCsDhcc0u9e8BrpJYjV2p6gyLWsZsGuo8Qnc",
  new_fingerprint: "SHA256:p2QAMXNIC1TJYWeIOttrVc98eGv9Lq0Zk2bJpqS7dFs",
})
const signIn = { snapshot: signedOut(), login: null }
const found = [
  { ip: "192.168.68.1", model: "X55Pro" },
  { ip: "192.168.68.57", model: "" },
]

/** Connected, but the router reported nothing. */
const noAnswer: Partial<UiSnapshot> = { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT }

const SHOTS: Shot[] = [
  { name: "overview-dark", appearance: "dark" },
  { name: "overview-light" },
  { name: "overview-1440-dark", size: [1440, 900], appearance: "dark" },
  { name: "overview-1440-light", size: [1440, 900] },
  { name: "overview-860-light", size: [860, 600] },
  { name: "overview-rail-light", size: [680, 700] },
  { name: "overview-failed-dark", appearance: "dark", changes: failed },
  { name: "overview-stale-light", changes: { pulled_at_unix: 1797705000 - 120 } },
  { name: "overview-many-units-dark", appearance: "dark", changes: { units: manyUnits } },
  { name: "phone-overview-dark", size: [390, 844], appearance: "dark" },
  { name: "phone-overview-light", size: [390, 844] },
  { name: "phone-overview-360-light", size: [360, 640] },
  { name: "phone-more-dark", size: [390, 844], appearance: "dark", tab: "More" },
  { name: "phone-landscape-dark", size: [844, 390], appearance: "dark" },
  { name: "units-all-dark", appearance: "dark", screen: "Deco units" },
  { name: "units-detail-light", screen: "Deco units", row: "Study", changes: { units: withUpdate } },
  { name: "phone-units-light", size: [390, 844], screen: "Deco units", changes: { units: withUpdate } },
  { name: "clients-dark", appearance: "dark", screen: "Clients" },
  { name: "clients-light", screen: "Clients", row: "Workstation ETH" },
  { name: "clients-many-1280-light", size: [1280, 800], screen: "Clients", changes: { clients: manyClients } },
  { name: "clients-no-match-dark", appearance: "dark", screen: "Clients", search: "printer" },
  { name: "phone-clients-light", size: [390, 844], touch: true, tab: "Clients" },
  { name: "phone-client-detail-dark", size: [390, 844], touch: true, appearance: "dark", tab: "Clients", row: "Studio Tablet" },
  { name: "tablet-clients-light", size: [768, 1024], touch: true, screen: "Clients", changes: { clients: manyClients } },
  { name: "connection-signed-out-dark", ...signIn, appearance: "dark" },
  { name: "connection-signed-out-light", ...signIn },
  { name: "connection-discovery-dark", ...signIn, appearance: "dark", found, press: "Toggle suggestions" },
  { name: "connection-connected-dark", appearance: "dark", screen: "Connection", press: "TMP call log" },
  {
    name: "connection-failed-light",
    screen: "Connection",
    snapshot: { ...signedOut(), status: "failed", error: "The Deco did not answer." },
  },
  { name: "connection-locked-dark", appearance: "dark", screen: "Connection", snapshot: away({ state: "locked" }) },
  { name: "connection-paused-dark", appearance: "dark", screen: "Connection", snapshot: away({ state: "paused" }) },
  {
    name: "connection-waiting-dark",
    appearance: "dark",
    screen: "Connection",
    snapshot: away({ state: "waiting", retry_at_unix: PULLED_AT + 47 }),
  },
  { name: "connection-unreachable-light", screen: "Connection", snapshot: away({ state: "unreachable" }) },
  { name: "connection-identity-dark", appearance: "dark", screen: "Connection", snapshot: identity },
  { name: "connection-trust-light", screen: "Connection", snapshot: identity, press: "Trust this Deco" },
  {
    name: "connection-unsupported-dark",
    appearance: "dark",
    screen: "Connection",
    snapshot: away({ state: "unsupported" }),
  },
  { name: "phone-connection-signed-out-light", ...signIn, size: [390, 844], touch: true },
  {
    name: "phone-connection-forget-dark",
    size: [390, 844],
    touch: true,
    appearance: "dark",
    screen: "Connection",
    press: "Forget saved login",
  },
  { name: "wifi-dark", appearance: "dark", screen: "Wi-Fi" },
  { name: "internet-dark", size: [960, 1000], appearance: "dark", screen: "Internet" },
  { name: "not-reported-dark", size: [960, 1000], appearance: "dark", screen: "Internet", changes: noAnswer },
  { name: "local-network-dark", size: [960, 900], appearance: "dark", screen: "Local network" },
  {
    name: "phone-local-network-dark",
    size: [390, 844],
    appearance: "dark",
    screen: "Local network",
    table: "Port forwarding",
  },
  { name: "security-dark", size: [960, 900], appearance: "dark", screen: "Security" },
  { name: "messages-dark", appearance: "dark", screen: "Messages" },
  { name: "about-dark", appearance: "dark", screen: "About" },
]

for (const { name, size = [960, 640], appearance = "light", touch = false, ...shot } of SHOTS) {
  test.describe(() => {
    test.use({ viewport: { width: size[0], height: size[1] }, hasTouch: touch })

    test(name, async ({ page }) => {
      const { snapshot = recordedSnapshot(shot.changes), login = LOGIN, found, tab, screen, search, row, table, press } = shot
      await open(page, { snapshot, login, found, appearance })
      if (tab) await page.getByRole("navigation").getByRole("button", { name: new RegExp(`^${tab}`) }).click()
      if (screen) await show(page, screen)
      if (search) await main(page).getByRole("searchbox").fill(search)
      if (row) await main(page).getByRole(size[0] < 600 ? "button" : "option", { name: row }).click()
      if (table) await main(page).getByRole("region", { name: table }).evaluate((it) => it.scrollBy(it.scrollWidth, 0))
      if (press) await main(page).getByRole("button", { name: press }).click()
      // No row may look hovered.
      await page.mouse.move(0, 0)
      await page.evaluate(() => document.fonts.ready)
      await expect(page).toHaveScreenshot(`${name}.png`)
    })
  })
}

// What looks different in a browser.
const WEB: {
  name: string
  size?: [number, number]
  appearance?: string
  refused?: string
  screen?: string
  snapshot?: UiSnapshot
  gone?: boolean
}[] = [
  { name: "web-sign-in-light" },
  { name: "web-sign-in-refused-dark", appearance: "dark", refused: "This is not the access password of this server." },
  { name: "phone-web-sign-in-dark", size: [390, 844], appearance: "dark" },
  { name: "web-connection-dark", appearance: "dark", screen: "Connection" },
  { name: "phone-web-connection-light", size: [390, 844], screen: "Connection" },
  { name: "web-connection-signed-out-light", screen: "Connection", snapshot: signedOut() },
  { name: "web-server-gone-light", screen: "Overview", gone: true },
  { name: "web-connection-gone-dark", appearance: "dark", screen: "Connection", gone: true },
]

for (const { name, size = [960, 640], appearance = "light", refused, screen, gone, ...shot } of WEB) {
  test.describe(() => {
    test.use({ viewport: { width: size[0], height: size[1] }, hasTouch: size[0] < 600 })

    test(name, async ({ page }) => {
      const refuse: Record<string, [number, string]> = refused ? { sign_in: [403, refused] } : {}
      const { snapshot = recordedSnapshot() } = shot
      await openWeb(page, { snapshot, login: LOGIN, appearance, signedIn: screen !== undefined, refuse })
      await expect(title(page)).toBeVisible()
      if (refused) {
        await page.getByLabel("Access password", { exact: true }).fill("x")
        await page.keyboard.press("Enter")
        await expect(page.getByText(refused)).toBeVisible()
      }
      if (screen) await show(page, screen)
      if (gone) {
        await setGone(page, true)
        await page.clock.runFor(4000)
        await expect(page.getByText("This page tries again by itself.")).toBeVisible()
      }
      await page.mouse.move(0, 0)
      await page.evaluate(() => document.fonts.ready)
      await expect(page).toHaveScreenshot(`${name}.png`)
    })
  })
}
