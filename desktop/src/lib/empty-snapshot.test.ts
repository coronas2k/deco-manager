import { describe, expect, it } from "vitest"
import { emptySnapshot } from "@/lib/empty-snapshot"

describe("emptySnapshot", () => {
  it("returns safe unreported defaults across all fields", () => {
    const snap = emptySnapshot()

    expect(snap.status).toBe("disconnected")
    expect(snap.internet).toBe("unreported")
    expect(snap.units_reported).toBe(false)
    expect(snap.clients_reported).toBe(false)
    expect(snap.messages_reported).toBe(false)
    expect(snap.client_filter).toBe("default")
    expect(snap.message_count).toBe(0)

    expect(snap.cpu).toBeNull()
    expect(snap.mem).toBeNull()
    expect(snap.qos_down).toBeNull()
    expect(snap.qos_up).toBeNull()
    expect(snap.speed_down).toBeNull()
    expect(snap.speed_up).toBeNull()
    expect(snap.speed_ping).toBeNull()
    expect(snap.speed_score).toBeNull()
    expect(snap.speed_when_unix).toBeNull()
    expect(snap.pulled_at_unix).toBeNull()

    expect(snap.host).toBe("")
    expect(snap.error).toBe("")
    expect(snap.network_name).toBe("")
    expect(snap.mode).toBe("")
    expect(snap.wan).toBe("")
    expect(snap.gateway).toBe("")
    expect(snap.dns).toBe("")
    expect(snap.lan).toBe("")
    expect(snap.ssid).toBe("")
    expect(snap.guest).toBe("")
    expect(snap.iot).toBe("")
    expect(snap.mlo).toBe("")
    expect(snap.speedtest_label).toBe("")
    expect(snap.parental).toBe("")
    expect(snap.ipv6).toBe("")
    expect(snap.doh).toBe("")
    expect(snap.upnp).toBe("")
    expect(snap.homeshield).toBe("")
    expect(snap.led_schedule).toBe("")
    expect(snap.wireless_link).toBe("")
    expect(snap.fast_roaming).toBe("")
    expect(snap.beamforming).toBe("")
    expect(snap.client_isolation).toBe("")
    expect(snap.reboot_schedule).toBe("")
    expect(snap.auto_update).toBe("")
    expect(snap.timezone).toBe("")
    expect(snap.lan_config).toBe("")
    expect(snap.dhcp_pool).toBe("")
    expect(snap.ddns).toBe("")
    expect(snap.iptv_vlan).toBe("")
    expect(snap.sip_alg).toBe("")
    expect(snap.mac_clone).toBe("")
    expect(snap.fixed_wan_port).toBe("")
    expect(snap.vpn_client).toBe("")
    expect(snap.internet_backup).toBe("")
    expect(snap.dpi_qos).toBe("")
    expect(snap.access_control).toBe("")
    expect(snap.network_quality).toBe("")
    expect(snap.family_time).toBe("")
    expect(snap.family_care).toBe("")
    expect(snap.sync_summary).toBe("")

    expect(snap.parental_reported).toBe(false)
    expect(snap.blocked_clients_reported).toBe(false)
    expect(snap.dhcp_leases_reported).toBe(false)
    expect(snap.reservations_reported).toBe(false)
    expect(snap.port_forwarding_reported).toBe(false)
    expect(snap.firmware_reported).toBe(false)
    expect(snap.static_routes_reported).toBe(false)
    expect(snap.access_control_list_reported).toBe(false)

    expect(snap.units).toEqual([])
    expect(snap.clients).toEqual([])
    expect(snap.wifi_bands).toEqual([])
    expect(snap.messages).toEqual([])
    expect(snap.parental_profiles).toEqual([])
    expect(snap.blocked_clients).toEqual([])
    expect(snap.dhcp_leases).toEqual([])
    expect(snap.reservations).toEqual([])
    expect(snap.port_forwarding).toEqual([])
    expect(snap.firmware_list).toEqual([])
    expect(snap.static_routes).toEqual([])
    expect(snap.access_control_list).toEqual([])
    expect(snap.log).toEqual([])
  })

  it("returns distinct object and array instances on each call", () => {
    const first = emptySnapshot()
    const second = emptySnapshot()

    expect(first).not.toBe(second)
    expect(first.units).not.toBe(second.units)
    expect(first.clients).not.toBe(second.clients)
    expect(first.wifi_bands).not.toBe(second.wifi_bands)
    expect(first.messages).not.toBe(second.messages)
    expect(first.parental_profiles).not.toBe(second.parental_profiles)
    expect(first.blocked_clients).not.toBe(second.blocked_clients)
    expect(first.dhcp_leases).not.toBe(second.dhcp_leases)
    expect(first.reservations).not.toBe(second.reservations)
    expect(first.port_forwarding).not.toBe(second.port_forwarding)
    expect(first.firmware_list).not.toBe(second.firmware_list)
    expect(first.static_routes).not.toBe(second.static_routes)
    expect(first.access_control_list).not.toBe(second.access_control_list)
    expect(first.log).not.toBe(second.log)

    first.status = "connected"
    first.units.push({
      mac: "AA:BB:CC:DD:EE:FF",
      nickname: "Main",
      model: "X50",
      ip: "192.168.68.1",
      hardware: "1.0",
      signal: "",
      online: true,
      main: true,
      depth: 0,
      firmware: "1.0.0",
      parent_mac: "",
      need_upgrade: false,
      new_version: "",
      cpu: null,
      mem: null,
      down_kbps: null,
      up_kbps: null,
    })
    first.clients.push({
      name: "Laptop",
      kind: "laptop",
      mac: "11:22:33:44:55:66",
      ip: "192.168.68.50",
      down_kbps: 100,
      up_kbps: 50,
      interface: "band5",
      online: true,
      internet_paused: false,
      enable_priority: false,
      unit_mac: "AA:BB:CC:DD:EE:FF",
    })
    first.wifi_bands.push({
      label: "5 GHz",
      ssid: "Home",
      channel: "36",
      width: "80 MHz",
      enabled: true,
      guest_ssid: "",
      guest_on: false,
    })
    first.messages.push({
      title: "New device",
      detail: "Connected",
      time_unix: 1_700_000_000,
      read: false,
    })
    first.log.push({
      when: "12:00:00",
      endpoint: "status",
      note: "ok",
      ok: true,
    })

    const third = emptySnapshot()
    expect(second.status).toBe("disconnected")
    expect(second.units).toEqual([])
    expect(second.clients).toEqual([])
    expect(second.wifi_bands).toEqual([])
    expect(second.messages).toEqual([])
    expect(second.log).toEqual([])

    expect(third.status).toBe("disconnected")
    expect(third.units).toEqual([])
    expect(third.clients).toEqual([])
    expect(third.wifi_bands).toEqual([])
    expect(third.messages).toEqual([])
    expect(third.log).toEqual([])
  })
})
