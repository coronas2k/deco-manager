import fs from "node:fs"
import path from "node:path"
import { fileURLToPath } from "node:url"
import { expect, test } from "@playwright/test"
import type { UiSnapshot } from "../src/lib/types"
import { installTauriMock } from "./tauri-mock"

const here = path.dirname(fileURLToPath(import.meta.url))
const rawTmp = JSON.parse(
  fs.readFileSync(path.join(here, "fixtures/tmp-raw-payloads.json"), "utf8"),
)
const paritySnapshot: UiSnapshot = JSON.parse(
  fs.readFileSync(path.join(here, "fixtures/tmp-parity-snapshot.json"), "utf8"),
)

function b64(encoded: string): string {
  return Buffer.from(encoded, "base64").toString("utf8")
}

test.describe("Raw TMP to rendered UI parity", () => {
  test("all 9 screens render values matching the underlying raw TMP payloads", async ({
    page,
  }) => {
    const pageErrors: string[] = []
    page.on("pageerror", (err) => pageErrors.push(err.message))

    await installTauriMock(page, {
      initialSnapshot: paritySnapshot,
      savedLogin: { host: rawTmp.meta.host, email: "owner@example.com" },
    })

    await page.goto("/")

    const rawUnits = rawTmp.device_list.device_list as Array<{
      device_id: string
      mac: string
      device_model: string
      custom_nickname: string
      software_ver: string
      online: boolean
    }>
    const rawClients = rawTmp.client_list.client_list as Array<{
      name: string
      mac: string
      ip: string
      online: boolean
      linked_device_info: { device_id: string; connection_type: string[] }
    }>
    const mainResource = rawTmp.device_resource_info.device_list[0]
    const expectedCpu = `${mainResource.cpu_usage}%`
    const expectedMem = `${Math.round((mainResource.memory_usage / mainResource.memory_total) * 100)}%`
    const unitNameById = new Map(rawUnits.map((u) => [u.device_id, b64(u.custom_nickname)]))

    const mainSsid = b64(rawTmp.wifi_bands_info.band2_4.host.ssid)
    const guestSsid = b64(rawTmp.wifi_bands_info.band2_4.guest.ssid)
    const iotSsid = b64(rawTmp.wifi_bands_info.band2_4.iot.ssid)
    const mloSsid = b64(rawTmp.mlo.mlo.ssid)
    const be63UpdateVer = b64(rawTmp.firmware.fw_list[1].new_version)

    const banner = page.getByRole("banner")

    // 1. Dashboard: WAN/LAN/Mode, unit & client counts, KB-ratio CPU/RAM, Speed Test, QoS
    await expect(banner.getByText("Dashboard", { exact: true })).toBeVisible()
    await expect(page.getByText("Online", { exact: true })).toBeVisible()
    await expect(
      page.getByText(`Dynamic IP · ${rawTmp.wan_lan_status.wan.ip_info.ip}`),
    ).toBeVisible()
    await expect(page.getByText(rawTmp.wan_lan_status.wan.ip_info.gateway)).toBeVisible()
    await expect(
      page.getByText(
        `${rawTmp.wan_lan_status.wan.ip_info.dns1} · ${rawTmp.wan_lan_status.wan.ip_info.dns2}`,
      ),
    ).toBeVisible()
    await expect(page.getByText(rawTmp.wan_lan_status.lan.ip_info.ip).first()).toBeVisible()
    await expect(page.getByText(rawTmp.operation_mode.mode, { exact: true })).toBeVisible()
    await expect(page.getByText(`${rawUnits.length}/${rawUnits.length} online`)).toBeVisible()
    const onlineClients = rawClients.filter((c) => c.online).length
    await expect(page.getByText(`${onlineClients}/${rawClients.length} online`)).toBeVisible()
    await expect(page.getByText(`${expectedCpu} / ${expectedMem}`)).toBeVisible()
    await expect(page.getByText("Down 2.6 Gbps · Up 1.3 Gbps")).toBeVisible()
    await expect(page.getByText(/Down 942 Mbps · Up 419 Mbps · 12 ms/)).toBeVisible()
    await expect(page.getByText(b64(rawTmp.parental_controls.owner_list[0].name))).toBeVisible()

    // 2. Deco Units: decoded nicknames, hierarchy, per-unit CPU/RAM & speeds,
    //    wireless_link_down -> Off, reboot schedule humanized, base64 firmware decoded
    await page.getByRole("button", { name: "Deco Units" }).click()
    await expect(banner.getByText("Deco Units", { exact: true })).toBeVisible()
    for (const unit of rawUnits) {
      await expect(page.getByText(b64(unit.custom_nickname))).toBeVisible()
      await expect(page.getByText(unit.mac)).toBeVisible()
    }
    await expect(
      page.getByText(`CPU / RAM ${expectedCpu} / ${expectedMem} · Down 28 Mbps · Up 4.2 Mbps`),
    ).toBeVisible()
    await expect(page.getByText("Down 12 Mbps · Up 850 kbps")).toBeVisible()
    await expect(page.getByText("On · Night mode 22:00–07:00")).toBeVisible()
    await expect(page.getByText("On · Weekly (Sun) · 05:00")).toBeVisible()
    await expect(page.getByText("Asia/Bahrain · UTC+03:00")).toBeVisible()
    await expect(page.getByText(`Update ${be63UpdateVer}`).first()).toBeVisible()
    const wirelessBackhaulRow = page.getByText("Wireless backhaul").locator("..")
    await expect(wirelessBackhaulRow.getByText("Off", { exact: true })).toBeVisible()

    // 3. Clients: decoded names, linked_device_info -> connection band & Deco unit name,
    //    live speed merge from 0x4014, Private MAC / Priority / Paused badges, Deco unit filter
    await page.getByRole("button", { name: "Clients" }).click()
    await expect(banner.getByText("Clients", { exact: true })).toBeVisible()
    for (const client of rawClients) {
      await expect(page.getByText(b64(client.name))).toBeVisible()
    }
    const tabletUnit = unitNameById.get(rawClients[0].linked_device_info.device_id)!
    const ethUnit = unitNameById.get(rawClients[1].linked_device_info.device_id)!
    const plugUnit = unitNameById.get(rawClients[2].linked_device_info.device_id)!
    await expect(page.getByText(`5 GHz · ${tabletUnit}`)).toBeVisible()
    await expect(page.getByText(`Wired · ${ethUnit}`)).toBeVisible()
    await expect(page.getByText(`2.4 GHz · ${plugUnit}`)).toBeVisible()
    await expect(page.getByText("19 Mbps")).toBeVisible()
    await expect(page.getByText("Private MAC")).toBeVisible()
    await expect(page.getByText("Priority")).toBeVisible()
    await expect(page.getByText("Paused")).toBeVisible()
    // Verify the Deco unit dropdown filter works (proves unit_mac populated from linked_device_info.device_id)
    await page.getByLabel("Filter by Deco unit").selectOption({ label: tabletUnit })
    await expect(page.getByText(`Showing 1 of ${rawClients.length}`)).toBeVisible()
    await expect(page.getByText(b64(rawClients[0].name))).toBeVisible()
    await expect(page.getByText(b64(rawClients[1].name))).toHaveCount(0)

    // 4. Wi-Fi: band5_1 + band5 merged into ONE "5 GHz" row with SSID + channel 48,
    //    nested band2_4.iot decoded, MLO decoded, Fast Roaming / Beamforming / Isolation
    await page.getByRole("button", { name: "Wi-Fi" }).click()
    await expect(banner.getByText("Wi-Fi", { exact: true })).toBeVisible()
    await expect(page.getByText(mainSsid, { exact: true }).first()).toBeVisible()
    await expect(page.getByText(`Off · ${guestSsid}`)).toBeVisible()
    await expect(page.getByText(`Off · ${iotSsid}`)).toBeVisible()
    await expect(page.getByText(`Off · ${mloSsid} · 5 GHz, 6 GHz`)).toBeVisible()
    await expect(page.getByText("5 GHz", { exact: true })).toHaveCount(1)
    await expect(
      page.getByText(
        `${mainSsid} · ch ${rawTmp.wifi_bands.band5.channel} · ${rawTmp.wifi_bands.band5.channel_width}`,
      ),
    ).toBeVisible()
    await expect(
      page.getByText(
        `${b64(rawTmp.wifi_bands_info.band6.host.ssid)} · ch ${rawTmp.wifi_bands.band6.channel} · ${rawTmp.wifi_bands.band6.channel_width}`,
      ),
    ).toBeVisible()
    await expect(page.getByText("Fast Roaming (802.11r)")).toBeVisible()

    // 5. Network: LAN/DHCP pool, IPv6, DoH, Fixed WAN, Static Routes, Leases, Reservations, Port Forwarding
    await page.getByRole("button", { name: "Network" }).click()
    await expect(banner.getByText("Network", { exact: true })).toBeVisible()
    await expect(
      page.getByText(`${rawTmp.lan_ip.ip} · ${rawTmp.lan_ip.mask}`),
    ).toBeVisible()
    await expect(
      page.getByText(
        `${rawTmp.dhcp_server.ip_start} – ${rawTmp.dhcp_server.ip_end} · GW ${rawTmp.dhcp_server.gateway}`,
      ),
    ).toBeVisible()
    await expect(
      page.getByText(
        `On · ${rawTmp.ipv6.wan.dial_type} · ${rawTmp.ipv6.wan.ip}`,
      ),
    ).toBeVisible()
    await expect(page.getByText(`On · ${rawTmp.doh.config.provider}`)).toBeVisible()
    await expect(page.getByText("Auto · Linked port 0 · 4 ports")).toBeVisible()
    await expect(page.getByText(rawTmp.static_routes.route_static_list[0].name)).toBeVisible()
    await expect(page.getByText(rawTmp.port_forwarding.port_forwarding_list[0].name)).toBeVisible()

    // 6. Security: HomeShield, Network Quality (3 unsafe alerts), Access Control, Family Time ("false" -> Off),
    //    Family Care ([] -> No profiles), Parental profile, Blocked client
    await page.getByRole("button", { name: "Security" }).click()
    await expect(banner.getByText("Security", { exact: true })).toBeVisible()
    await expect(page.getByText("Web · IoT")).toBeVisible()
    await expect(
      page.getByText("Channels optimal · 3 alerts (upnp, wps, firmware ver)"),
    ).toBeVisible()
    await expect(page.getByText("Block list · Guest isolated")).toBeVisible()
    const familyTimeRow = page.getByText("Family Time").locator("..")
    await expect(familyTimeRow.getByText("Off", { exact: true })).toBeVisible()
    await expect(page.getByText("No profiles")).toBeVisible()
    await expect(page.getByText(b64(rawTmp.parental_controls.owner_list[0].name))).toBeVisible()
    await expect(page.getByText("2 devices · Filter: teen · Time limits, Bedtime")).toBeVisible()
    await expect(page.getByText(rawTmp.access_control_white_list.client_list[0].name)).toBeVisible()
    await expect(page.getByText(b64(rawTmp.blocked_list.client_list[0].name))).toBeVisible()

    // 7. Messages: decoded base64 notifications
    await page.getByRole("button", { name: "Messages" }).click()
    await expect(banner.getByText("Messages", { exact: true })).toBeVisible()
    for (const msg of rawTmp.messages.message_list as Array<{ content: string }>) {
      await expect(page.getByText(b64(msg.content))).toBeVisible()
    }

    // 8. Services: TMP call log records present
    await page.getByRole("button", { name: "Services" }).click()
    await expect(banner.getByText("Services", { exact: true })).toBeVisible()
    await page.getByRole("button", { name: /TMP call log/ }).click()
    await expect(page.getByText("device_list 0x400F")).toBeVisible()
    await expect(page.getByText("network_quality 0x4265")).toBeVisible()

    // 9. About: read-only metadata visible
    await page.getByRole("button", { name: "About" }).click()
    await expect(banner.getByText("About", { exact: true })).toBeVisible()
    await expect(page.getByText("TMP channel over SSH")).toBeVisible()
    const writesRow = page.getByText("Writes", { exact: true }).locator("..")
    await expect(writesRow.getByText("None", { exact: true })).toBeVisible()

    expect(pageErrors).toEqual([])
  })
})
