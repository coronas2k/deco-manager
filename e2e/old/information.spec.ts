import AxeBuilder from "@axe-core/playwright"
import type { Locator, Page } from "@playwright/test"
import { readFileSync } from "node:fs"
import type { UiSnapshot } from "../../src/bindings/UiSnapshot.ts"
import { connected, expect, LOGIN, open, PULLED_AT, recordedSnapshot, signedOut, test, unit } from "../fixtures.ts"
import { main, SCREENS, show, title } from "./pages.ts"

const emit = (page: Page, snap: UiSnapshot) => page.evaluate((it) => window.__EMIT__(it), snap)

/** Each row of the value lists as "label: value", from top to bottom. */
const rows = (within: Locator) =>
  within
    .locator("dl > div")
    .evaluateAll((all) =>
      all.map((row) =>
        ["dt", "dd"]
          .map((it) => (row.querySelector(it) as HTMLElement).innerText.replace(/\s+/g, " ").replace(/— ?Not reported/, "—").trim())
          .join(": "),
      ),
    )

const details = (page: Page) => page.getByRole("region", { name: "Details" })
const option = (page: Page, name: string | RegExp) => page.getByRole("option", { name })

/** The connected app when the router reported nothing at all. */
const nothing = (page: Page) =>
  open(page, { snapshot: { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT }, login: LOGIN })

test.describe("Deco units", () => {
  test.use({ viewport: { width: 960, height: 640 } })

  test("starts with all Decos: mesh, maintenance and firmware", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await expect(page.getByRole("option")).toHaveCount(4)
    await expect(option(page, /^All Decos/)).toHaveAttribute("aria-selected", "true")
    expect(await rows(details(page))).toEqual([
      "Wireless backhaul: Off",
      "Unit LEDs: On · Night mode 22:00–07:00",
      "System time: Asia/Bahrain · UTC+03:00",
      "Auto-update: Off",
      "Scheduled reboot: On · Weekly (Sun) · 05:00",
      "X55Pro: — · Up to date",
      "BE63: — · Update 1.3.6 Build 26111812 Rel. 22591",
    ])
  })

  test("shows every value of one Deco in order", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^Main Hall/).click()
    await expect(details(page)).toContainText("Main · Online")
    expect(await rows(details(page))).toEqual([
      "Download: 28 Mbps",
      "Upload: 4.2 Mbps",
      "CPU: 14%",
      "RAM: 50%",
      "Connected through: Internet",
      "Online clients: 1 Show clients",
      "IP address: 192.168.68.1",
      "MAC address: AA-11-22-33-44-01",
      "Model: BE63",
      "Hardware: 2.0",
      "Firmware: 1.3.5 Build 26071712 Rel. 18941",
      "Update: Up to date",
    ])
    await option(page, /^Loft/).click()
    await expect(details(page)).toContainText("Satellite · Online")
    const loft = await rows(details(page))
    expect(loft).toContain("Connected through: Study")
    expect(loft).toContain("Wireless signal: 2.4 GHz 2 · 5 GHz 3 · 6 GHz 2")
    expect(loft.slice(0, 4)).toEqual(["Download: 0 kbps", "Upload: 0 kbps", "CPU: —", "RAM: —"])
  })

  test("shows the sum of the clients where a satellite reports no speed", async ({ page }) => {
    const snap = recordedSnapshot()
    const loft = snap.units[2]
    const clients = [
      { ...snap.clients[0], mac: "1", unit_mac: loft.mac, down_kbps: 2000, up_kbps: 10 },
      { ...snap.clients[0], mac: "2", unit_mac: loft.mac, down_kbps: 600, up_kbps: 8 },
    ]
    await connected(page, { clients })
    await show(page, "Deco units")
    await expect(option(page, /^Loft/)).toContainText("2.6 Mbps")
    await expect(page.getByText("Satellites that report no speed show the sum of their clients.")).toBeVisible()
    await option(page, /^Loft/).click()
    expect((await rows(details(page))).slice(0, 2)).toEqual(["Download: 2.6 Mbps", "Upload: 18 kbps"])
    await expect(details(page)).toContainText("This Deco reports no speed of its own.")
    await option(page, /^Study/).click()
    await expect(details(page)).not.toContainText("reports no speed of its own")
  })

  test("marks an offline Deco and one with an update", async ({ page }) => {
    const units = [
      unit({ mac: "1", nickname: "Hall", main: true }),
      unit({ mac: "2", nickname: "Garage", online: false, need_upgrade: true }),
      unit({ mac: "3", nickname: "Attic", need_upgrade: true, new_version: "1.3.6" }),
    ]
    await connected(page, { units })
    await show(page, "Deco units")
    await expect(option(page, /^All Decos/)).toContainText("3 units, 2 updates")
    await expect(option(page, /^Garage/)).toContainText("Offline")
    await expect(option(page, /^Attic/)).toContainText("Update available")
    await option(page, /^Garage/).click()
    await expect(details(page)).toContainText("Satellite · Offline")
    await option(page, /^Attic/).click()
    expect(await rows(details(page))).toContain("Update Install it from the TP-Link Deco app.: Update 1.3.6")
  })

  test("indents by depth, four levels at most", async ({ page }) => {
    const units = Array.from({ length: 7 }, (_, i) =>
      unit({ mac: `${i}`, nickname: `Deco ${i}`, main: i === 0, depth: i, parent_mac: `${i - 1}` }),
    )
    await connected(page, { units })
    await show(page, "Deco units")
    const left = await page
      .getByRole("option")
      .evaluateAll((all) => all.map((it) => Math.round(it.firstElementChild!.getBoundingClientRect().left)))
    expect(left.map((x) => x - left[0])).toEqual([0, 0, 16, 32, 48, 64, 64, 64])
  })

  test("moves through the list with the keyboard", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^All Decos/).focus()
    await page.keyboard.press("ArrowDown")
    await expect(option(page, /^Main Hall/)).toBeFocused()
    await expect(option(page, /^Main Hall/)).toHaveAttribute("aria-selected", "true")
    await expect(details(page).getByRole("heading").first()).toHaveText("Main Hall")
    await page.keyboard.press("End")
    await expect(option(page, /^Loft/)).toBeFocused()
    await page.keyboard.press("ArrowDown")
    await expect(option(page, /^Loft/)).toBeFocused()
    await page.keyboard.press("Home")
    await expect(details(page).getByRole("heading").first()).toHaveText("All Decos")
    await expect(page.locator("[role=option][tabindex='0']")).toHaveCount(1)
  })

  test("keeps the choice and the focus during a refresh", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^Study/).click()
    await option(page, /^Study/).focus()
    const next = recordedSnapshot()
    next.units[1].down_kbps = 50_000
    await emit(page, next)
    await expect(details(page)).toContainText("50 Mbps")
    await expect(option(page, /^Study/)).toBeFocused()
    await emit(page, recordedSnapshot({ units: next.units.slice(0, 1) }))
    await expect(details(page).getByRole("heading").first()).toHaveText("Study")
    await expect(details(page)).toContainText("No longer reported by the Deco")
  })

  test("opens the Deco that was chosen on the map, and its clients", async ({ page }) => {
    await connected(page)
    await main(page).getByRole("button", { name: /^Study/ }).click()
    await expect(option(page, /^Study/)).toHaveAttribute("aria-selected", "true")
    await page.getByRole("button", { name: "Show clients" }).click()
    await expect(title(page)).toHaveText("Clients")
  })

  test("tells no units from units that were not reported", async ({ page }) => {
    await nothing(page)
    await show(page, "Deco units")
    const list = main(page).locator("[data-split] > :first-child")
    await expect(list.locator("p")).toHaveText("Not reported")
    await expect(details(page).locator("dd").filter({ hasText: /^Not reported$/ })).toHaveCount(5)
    await emit(page, { ...signedOut(), status: "connected", pulled_at_unix: PULLED_AT, units_reported: true })
    await expect(list.locator("p")).toHaveText("No Deco units are connected to this network.")
  })

  test("copies an address, and says so once", async ({ page, browserName }) => {
    if (browserName === "chromium") await page.context().grantPermissions(["clipboard-read", "clipboard-write"])
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^Main Hall/).click()
    await page.evaluate(() => {
      const copied: string[] = []
      Object.assign(window, { copied })
      navigator.clipboard.writeText = async (text) => void copied.push(text)
    })
    await page.getByRole("button", { name: "Copy MAC address" }).click()
    await expect(details(page).getByRole("status").filter({ hasText: "Copied" })).toHaveCount(1)
    expect(await page.evaluate(() => (window as unknown as { copied: string[] }).copied)).toEqual(["AA-11-22-33-44-01"])
    await page.clock.runFor(2100)
    await expect(details(page).getByRole("status").filter({ hasText: "Copied" })).toHaveCount(0)
  })

  test("selects the address when it cannot be copied", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^Main Hall/).click()
    await page.evaluate(() => {
      navigator.clipboard.writeText = () => Promise.reject(new Error("refused"))
    })
    await page.getByRole("button", { name: "Copy IP address" }).click()
    await expect(details(page).getByText("Could not copy")).toBeVisible()
    expect(await page.evaluate(() => getSelection()?.toString())).toBe("192.168.68.1")
  })

  test("is one list and one screen for each Deco on a phone", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 })
    await connected(page)
    await show(page, "Deco units")
    await expect(page.getByRole("option")).toHaveCount(0)
    const list = main(page).getByRole("list", { name: "Deco units" })
    await expect(list.getByRole("button")).toHaveCount(4)
    await list.getByRole("button", { name: /^Study/ }).click()
    await expect(main(page).getByRole("heading").first()).toHaveText("Study")
    await expect(title(page)).toBeFocused()
    await page.getByRole("button", { name: "Back to Deco units" }).click()
    await expect(list.getByRole("button", { name: /^Study/ })).toBeFocused()
    await list.getByRole("button", { name: /^All Decos/ }).click()
    await expect(main(page)).toContainText("Wireless backhaul")
  })

  test("keeps the chosen Deco when the window changes its size", async ({ page }) => {
    await connected(page)
    await show(page, "Deco units")
    await option(page, /^Study/).click()
    await page.setViewportSize({ width: 390, height: 844 })
    await expect(main(page).getByRole("heading").first()).toHaveText("Study")
    await page.getByRole("button", { name: "Back to Deco units" }).click()
    await expect(main(page).getByRole("list", { name: "Deco units" })).toBeVisible()
    await main(page).getByRole("button", { name: /^Loft/ }).click()
    await page.setViewportSize({ width: 960, height: 640 })
    await expect(option(page, /^Loft/)).toHaveAttribute("aria-selected", "true")
  })
})

/** Where the text of each section starts: its heading, then its rows, or the one sentence in their place. */
const sections = (page: Page) =>
  main(page)
    .locator("section")
    .evaluateAll((all) => all.map((it) => (it as HTMLElement).innerText.replace(/\s+/g, " ").trim()))

test.describe("Wi-Fi", () => {
  test("shows networks, bands and radio in order", async ({ page }) => {
    await connected(page)
    await show(page, "Wi-Fi")
    await expect(main(page).getByRole("heading")).toHaveText(["Networks", "Bands", "Radio behaviour"])
    expect(await rows(main(page))).toEqual([
      "Main: Home Mesh",
      "Guest: Off · Home Mesh_Guest",
      "IoT: Off · Home Mesh_IoT",
      "MLO: Off · Home Mesh_MLO · 5 GHz, 6 GHz",
      "2.4 GHz: Home Mesh · ch 2 · 40MHz",
      "5 GHz: Home Mesh · ch 48 · 160MHz",
      "6 GHz: Home Mesh 6Ghz · ch 69 · 320MHz",
      "Fast Roaming (802.11r): On",
      "Beamforming: On",
      "Client Isolation: Off",
    ])
    await expect(page.locator("body")).not.toContainText(/password/i)
  })

  test("says once that the bands are missing", async ({ page }) => {
    await nothing(page)
    await show(page, "Wi-Fi")
    expect((await rows(main(page))).filter((it) => it.startsWith("Bands"))).toEqual(["Bands: Not reported"])
  })
})

test.describe("Internet", () => {
  test("shows every value in order", async ({ page }) => {
    await connected(page)
    await show(page, "Internet")
    await expect(main(page).getByRole("heading")).toHaveText([
      "Connection",
      "WAN port and address",
      "Last speed test",
      "Traffic and backup",
    ])
    expect(await rows(main(page))).toEqual([
      "Status: Online",
      "WAN: Dynamic IP · 203.0.113.42",
      "Gateway: 203.0.113.1",
      "DNS: 1.1.1.1 · 9.9.9.9",
      "IPv6: On · dynamic_ip · 2001:db8::42",
      "Secure DNS (DoH): On · Cloudflare",
      "Fixed WAN Port: Auto · Linked port 0 · 4 ports",
      "MAC Clone: Off",
      "IPTV / VLAN: Off",
      "DDNS: Off",
      "Download: 942 Mbps",
      "Upload: 419 Mbps",
      "Latency: 12 ms",
      "Score: 60 of 60",
      "QoS bandwidth setting: Down 2.6 Gbps · Up 1.3 Gbps",
      "DPI / AI-QoS: Off",
      "Internet Backup: Off",
      "VPN Client: Off",
    ])
    await expect(main(page)).toContainText("Download result: ≥ 50 Mbps")
    await expect(main(page).getByRole("button")).toHaveCount(3)
    for (const name of ["Copy WAN", "Copy Gateway", "Copy IPv6"]) {
      await expect(main(page).getByRole("button", { name })).toBeVisible()
    }
  })

  test("copies the address without the words around it", async ({ page }) => {
    await connected(page)
    await show(page, "Internet")
    await page.evaluate(() => {
      navigator.clipboard.writeText = async (text) => void Object.assign(window, { copied: text })
    })
    for (const [name, address] of [
      ["WAN", "203.0.113.42"],
      ["IPv6", "2001:db8::42"],
    ]) {
      await main(page).getByRole("button", { name: `Copy ${name}` }).click()
      expect(await page.evaluate(() => (window as unknown as { copied: string }).copied)).toBe(address)
    }
  })

  test("tells a speed test, none and no answer apart", async ({ page }) => {
    const speedTest = main(page).locator("section", { has: page.getByRole("heading", { name: "Last speed test" }) })
    const none = { speed_down: null, speed_up: null, speed_ping: null, speed_score: null, speed_when_unix: null }
    await connected(page, { ...none, speedtest_label: "no result" })
    await show(page, "Internet")
    await expect(speedTest).toHaveText("Last speed test No resultRun a speed test in the TP-Link Deco app.")
    await expect(speedTest.getByRole("button")).toHaveCount(0)
    await emit(page, recordedSnapshot({ ...none, speedtest_label: "" }))
    await expect(speedTest).toHaveText("Last speed test Not reported")
    await emit(page, recordedSnapshot({ ...none, speedtest_label: "8 – 15 Mbps", speed_down: 9000, speed_up: 0, speed_ping: 0 }))
    expect(await rows(speedTest)).toEqual(["Download: 9.0 Mbps", "Upload: --"])
  })

  test("names the state of the internet", async ({ page }) => {
    await connected(page, { internet: "offline" })
    await show(page, "Internet")
    expect(await rows(main(page))).toContain("Status: Offline")
    await emit(page, recordedSnapshot({ internet: "unreported" }))
    expect(await rows(main(page))).toContain("Status: Not reported")
  })
})

test.describe("Local network", () => {
  const cells = (page: Page, name: string) =>
    main(page)
      .getByRole("table", { name })
      .locator("tr")
      .evaluateAll((all) => all.map((row) => [...row.children].map((it) => it.textContent)))

  test("shows the router and four tables", async ({ page }) => {
    await connected(page)
    await show(page, "Local network")
    expect(await rows(main(page))).toEqual([
      "LAN IP: 192.168.68.1 · 255.255.252.0",
      "DHCP Pool: 192.168.68.50 – 192.168.71.250 · GW 192.168.68.1",
      "UPnP: On",
      "SIP ALG: On",
    ])
    await expect(main(page).getByRole("columnheader")).toHaveCount(17)
    expect(await cells(page, "DHCP leases")).toEqual([
      ["Name", "IP", "MAC", "Lease"],
      ["Workstation ETH", "192.168.68.81", "20-43-A8-C7-62-2B", expect.stringMatching(/12/)],
    ])
    expect(await cells(page, "DHCP reservations")).toEqual([
      ["Name", "IP", "MAC"],
      ["Workstation ETH", "192.168.68.81", "20-43-A8-C7-62-2B"],
    ])
    expect(await cells(page, "Port forwarding")).toEqual([
      ["Service", "Protocol", "External", "Internal", "Status"],
      ["WireGuard", "UDP", "51820", "192.168.68.81:51820", "Enabled"],
    ])
    expect(await cells(page, "Static routes")).toEqual([
      ["Name", "Network", "Gateway", "Interface", "Status"],
      ["Lab Subnet", "10.20.0.0 / 255.255.255.0", "192.168.68.254", "LAN", "Enabled"],
    ])
  })

  test("falls back to the plain address and to a dash", async ({ page }) => {
    const [rule] = recordedSnapshot().port_forwarding
    await connected(page, {
      lan_config: "",
      lan: "10.0.0.1",
      port_forwarding: [{ ...rule, enabled: false }, { ...rule, protocol: "", enabled: null }],
    })
    await show(page, "Local network")
    expect(await rows(main(page))).toContain("LAN IP: 10.0.0.1")
    const rules = await cells(page, "Port forwarding")
    expect(rules[1].at(-1)).toBe("Disabled")
    expect([rules[2][1], rules[2].at(-1)]).toEqual(["—", "—"])
  })

  test("tells an empty table from one that was not reported", async ({ page }) => {
    await nothing(page)
    await show(page, "Local network")
    expect((await sections(page)).slice(1)).toEqual([
      "DHCP leases Not reported",
      "DHCP reservations Not reported",
      "Port forwarding Not reported",
      "Static routes Not reported",
    ])
    await emit(
      page,
      recordedSnapshot({ dhcp_leases: [], reservations: [], port_forwarding: [], static_routes: [] }),
    )
    await expect(main(page)).toContainText("No static routes")
    await expect(main(page).getByRole("table")).toHaveCount(0)
    expect((await sections(page)).slice(1)).toEqual([
      "DHCP leases 0 No active DHCP leases",
      "DHCP reservations 0 No address reservations",
      "Port forwarding 0 No port forwarding rules",
      "Static routes 0 No static routes",
    ])
  })

  test("scrolls a wide table by keyboard, and only the table", async ({ page }) => {
    const [route] = recordedSnapshot().static_routes
    for (const [width, height] of [
      [860, 600],
      [390, 844],
    ]) {
      await page.setViewportSize({ width, height })
      await connected(page, { static_routes: [{ ...route, name: "Lab", interface: "a-very-long-interface-name-for-a-bridge-0123456789" }] })
      await show(page, "Local network")
      const region = main(page).getByRole("region", { name: "Static routes" })
      await expect(region).toHaveAttribute("tabindex", "0")
      await region.focus()
      await page.keyboard.press("ArrowRight")
      await page.clock.runFor(500)
      await expect.poll(() => region.evaluate((it) => it.scrollLeft)).toBeGreaterThan(0)
      expect(await main(page).evaluate((it) => it.scrollWidth <= it.clientWidth)).toBe(true)
    }
  })
})

test.describe("Security", () => {
  test("shows all rows and three lists in order", async ({ page }) => {
    await connected(page)
    await show(page, "Security")
    await expect(main(page).getByRole("heading")).toHaveText([
      "Protection",
      "Family",
      "Parental profiles 1",
      "Access control",
      "Access control list 1",
      "Blocked clients 1",
    ])
    expect(await rows(main(page))).toEqual([
      "HomeShield: Web · IoT",
      "Network Quality: Channels optimal · 3 alerts (upnp, wps, firmware ver)",
      "Parental controls: Kids",
      "Family Time: Off",
      "Family Care: No profiles",
      "Kids 2 devices · Filter: teen · Time limits, Bedtime: Active",
      "Access Control: Block list · Guest isolated",
      expect.stringMatching(/^Workstation ETH PC · 20-43-A8-C7-62-2B: Listed$/),
      "Unknown Phone Phone · DE-AD-BE-EF-00-11: Blocked",
    ])
  })

  test("shows a paused profile and names what has no name", async ({ page }) => {
    const snap = recordedSnapshot()
    await connected(page, {
      parental_profiles: [
        { ...snap.parental_profiles[0], name: "", internet_blocked: true, client_count: 0, filter_level: "", time_limits_enabled: false, bed_time_enabled: false },
      ],
      blocked_clients: [{ name: "", kind: "", mac: "AA-BB-CC-DD-EE-FF" }],
    })
    await show(page, "Security")
    const all = await rows(main(page))
    expect(all).toContain("Unnamed profile: Paused")
    expect(all).toContain("Unknown device AA-BB-CC-DD-EE-FF: Blocked")
  })

  test("tells empty lists from lists that were not reported", async ({ page }) => {
    await nothing(page)
    await show(page, "Security")
    const lists = async () => (await sections(page)).filter((_, i) => [2, 4, 5].includes(i))
    expect(await lists()).toEqual([
      "Parental profiles Not reported",
      "Access control list Not reported",
      "Blocked clients Not reported",
    ])
    await emit(page, recordedSnapshot({ parental_profiles: [], access_control_list: [], blocked_clients: [] }))
    await expect(main(page)).toContainText("No blocked clients")
    expect(await lists()).toEqual([
      "Parental profiles 0 No parental control profiles",
      "Access control list 0 No access control entries",
      "Blocked clients 0 No blocked clients",
    ])
  })
})

test.describe("Messages", () => {
  const NOTE = /^Read-only\. Approving requests stays in the Deco mobile app\./

  test("shows each message with its title in words", async ({ page }) => {
    await connected(page)
    await show(page, "Messages")
    const items = main(page).getByRole("listitem")
    await expect(items).toHaveCount(2)
    await expect(items.nth(0)).toContainText("New device joined")
    await expect(items.nth(0)).toContainText("Unread")
    await expect(items.nth(0)).toContainText("Studio Tablet joined the network")
    await expect(items.nth(1)).toContainText("Firmware update available")
    await expect(items.nth(1)).not.toContainText("Unread")
    await expect(main(page).getByRole("button")).toHaveCount(0)
    await expect(main(page).getByText(NOTE)).toBeVisible()
  })

  test("leaves out a time and a detail that are missing", async ({ page }) => {
    await connected(page, { messages: [{ title: "", detail: "", time_unix: 0, read: true }] })
    await show(page, "Messages")
    await expect(main(page).getByRole("listitem")).toHaveText("Message")
  })

  test("tells no answer, a count without text, and no messages apart", async ({ page }) => {
    await nothing(page)
    await show(page, "Messages")
    await expect(main(page)).toContainText("Not reportedDeco does not ask for messages, because reading them might mark them as read.")
    await expect(main(page).getByText(NOTE)).toBeVisible()
    await emit(page, recordedSnapshot({ messages: [], message_count: 3 }))
    await expect(main(page)).toContainText("3 messagesThe Deco reported a count but no text.")
    await expect(main(page).getByText(NOTE)).toBeVisible()
    await emit(page, recordedSnapshot({ messages: [], message_count: 0 }))
    await expect(main(page)).toContainText("No messages")
    await expect(main(page).getByText(NOTE)).toBeVisible()
  })
})

test.describe("About", () => {
  test("shows the version and how the app reads, in every state", async ({ page }) => {
    const { version } = JSON.parse(readFileSync(new URL("../../package.json", import.meta.url), "utf8")) as { version: string }
    await open(page, { snapshot: signedOut() })
    await show(page, "About")
    expect(await rows(main(page))).toEqual([
      `Version: ${version}`,
      "Data source: TMP channel over SSH",
      "Writes: Night mode of the unit LEDs, Fast Roaming, Beamforming, Client Isolation, UPnP, SIP ALG",
      "Refresh: On connect, every 30 s, the client list every 2 min (auto-refresh on), and on Refresh data now",
    ])
    await expect(main(page)).toContainText("Deco shows information from your router. It changes only the settings listed under Writes, and only when you use their switch.")
  })

  test("follows the choice for auto-refresh", async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("deco-auto-refresh", "off"))
    await connected(page)
    await show(page, "About")
    expect(await rows(main(page))).toContain("Refresh: On connect and on Refresh data now (auto-refresh off)")
  })
})

// What every one of these screens has to do. A new screen is added to this list.
const long = "Very-long-name-without-a-space-0123456789-0123456789-0123456789-01"
const arabic = "الطابق الثالث"
const html = '<b onclick="alert(1)">Hall</b>'

/** Every text and every list has something difficult in it. */
function difficult(): UiSnapshot {
  const snap = recordedSnapshot()
  const name = [long, arabic, html]
  const text = Object.fromEntries(
    Object.entries(snap).flatMap(([key, value]) =>
      typeof value === "string" && !["status", "host", "error", "internet", "client_filter", "sync_summary"].includes(key)
        ? [[key, `On · ${long} · ${arabic} · 2001:db8:aaaa:bbbb:cccc:dddd:eeee:ffff`]]
        : [],
    ),
  )
  const three = <T extends object>(list: T[], field: keyof T) => name.map((it) => ({ ...list[0], [field]: it }))
  return {
    ...snap,
    ...text,
    units: name.map((nickname, i) =>
      unit({ mac: `02:00:00:00:00:0${i}`, nickname, main: i === 0, depth: i * 2, need_upgrade: true, new_version: long, down_kbps: 942_000 }),
    ),
    firmware_list: three(snap.firmware_list, "model"),
    wifi_bands: three(snap.wifi_bands, "ssid"),
    dhcp_leases: three(snap.dhcp_leases, "name"),
    reservations: three(snap.reservations, "name"),
    port_forwarding: three(snap.port_forwarding, "name"),
    static_routes: three(snap.static_routes, "name"),
    parental_profiles: three(snap.parental_profiles, "name"),
    access_control_list: three(snap.access_control_list, "name"),
    blocked_clients: three(snap.blocked_clients, "name"),
    messages: three(snap.messages, "title"),
    clients: three(snap.clients, "name").map((client, i) => ({ ...client, mac: `02:00:00:00:01:0${i}`, unit_mac: `02:00:00:00:00:0${i}` })),
  }
}

/** Opens the details of the first Deco or client, on a phone and beside the list. */
async function openFirst(page: Page, name: string): Promise<void> {
  if (name !== "Deco units" && name !== "Clients") return
  const first = main(page).getByRole("button", { name: long }).first()
  if (await first.isVisible()) await first.click()
  else await main(page).getByRole("listbox").getByRole("option", { name: new RegExp(`^${long}`) }).click()
}

for (const [width, height, touch] of [
  [320, 568, true],
  [390, 844, true],
  [844, 390, true],
  [680, 900, true],
  [768, 1024, true],
  [860, 600, false],
  [960, 640, false],
  [1440, 900, false],
] as const) {
  test.describe(`${width}x${height}`, () => {
    test.use({ viewport: { width, height }, hasTouch: touch })

    test("holds difficult text and stays inside the window", async ({ page }) => {
      await open(page, { snapshot: difficult(), login: LOGIN })
      for (const name of SCREENS) {
        await show(page, name)
        for (const step of ["first", "chosen"]) {
          if (step === "chosen") await openFirst(page, name)
          const found = await page.evaluate(() => {
            const outside = [...document.querySelectorAll("main, main *")].filter((it) => {
              const region = it.closest("[role=region]:has(table)")
              if (region && region !== it) return false
              const box = it.getBoundingClientRect()
              return !it.closest(".sr-only") && box.width > 0 && box.right > innerWidth + 0.5
            })
            const small = [...document.querySelectorAll("main button, main [role=option]")].filter((it) => {
              const box = it.getBoundingClientRect()
              return box.width > 0 && (box.width < 47.9 || box.height < 47.9)
            })
            return {
              outside: outside.slice(0, 5).map((it) => it.outerHTML.slice(0, 120)),
              small: matchMedia("(pointer: coarse)").matches ? small.map((it) => it.outerHTML.slice(0, 120)) : [],
              images: document.querySelectorAll("main [onclick]").length,
            }
          })
          expect.soft(found, `${name}, ${step}`).toEqual({ outside: [], small: [], images: 0 })
        }
      }
    })
  })
}

for (const appearance of ["light", "dark"]) {
  for (const [width, height] of [
    [960, 640],
    [390, 844],
  ]) {
    test(`information has no accessibility errors in ${appearance} at ${width}`, async ({ page }) => {
      test.slow()
      await page.setViewportSize({ width, height })
      await open(page, { snapshot: difficult(), login: LOGIN, appearance })
      for (const name of SCREENS) {
        await show(page, name)
        for (const step of ["first", "chosen"]) {
          if (step === "chosen") await openFirst(page, name)
          const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"]).analyze()
          expect.soft(violations.map((it) => `${name}: ${it.id}: ${it.nodes.map((node) => node.target).join(", ")}`)).toEqual([])
        }
      }
    })
  }
}

test("scrolls a long screen by keyboard", async ({ page }) => {
  await page.setViewportSize({ width: 860, height: 600 })
  await connected(page)
  for (const name of ["Wi-Fi", "Security"]) {
    await show(page, name)
    await expect(main(page)).toHaveAttribute("tabindex", "0")
    await page.getByRole("button", { name: "Refresh data now" }).focus()
    await page.keyboard.press("Tab")
    await expect(main(page)).toBeFocused()
    await page.keyboard.press("End")
    await page.clock.runFor(500)
    await expect.poll(() => main(page).evaluate((it) => it.scrollTop)).toBeGreaterThan(0)
  }
  await show(page, "About")
  await expect(main(page)).toHaveAttribute("tabindex", "-1")
})

test("a region keeps the focus and its ring when its content gets shorter", async ({ page }) => {
  await page.setViewportSize({ width: 700, height: 600 })
  const [route] = recordedSnapshot().static_routes
  await connected(page, { static_routes: [{ ...route, interface: "a-very-long-interface-name-for-a-bridge-0123456789" }] })
  for (const [name, region] of [
    ["Wi-Fi", main(page)],
    ["Local network", main(page).getByRole("region", { name: "Static routes" })],
  ] as const) {
    await show(page, name)
    await expect(region).toHaveAttribute("tabindex", "0")
    await region.focus()
    await page.setViewportSize({ width: 6000, height: 6000 })
    await expect.poll(() => region.evaluate((it) => it.scrollHeight > it.clientHeight || it.scrollWidth > it.clientWidth)).toBe(false)
    await page.clock.runFor(500)
    await expect(region).toBeFocused()
    await expect(region).toHaveAttribute("tabindex", "0")
    await region.evaluate((it: HTMLElement) => it.blur())
    await expect(region).not.toHaveAttribute("tabindex", "0")
    await page.setViewportSize({ width: 700, height: 600 })
  }
})

test("never shows an empty or a broken value", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 })
  await nothing(page)
  for (const name of SCREENS) {
    await show(page, name)
    await expect(main(page)).not.toContainText(/undefined|null|NaN|\[object/)
    for (const row of await rows(main(page))) expect(row, name).toMatch(/^.+: .+$/)
  }
})
