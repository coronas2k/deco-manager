export interface UiLogLine {
  when: string
  endpoint: string
  note: string
  ok: boolean
}

export interface UiUnit {
  mac: string
  nickname: string
  model: string
  ip: string
  hardware: string
  signal: string
  online: boolean
  main: boolean
  depth: number
  firmware: string
  parent_mac: string
  need_upgrade: boolean
  new_version: string
  cpu: number | null
  mem: number | null
  down_kbps: number | null
  up_kbps: number | null
}

export interface UiWifiBand {
  label: string
  ssid: string
  channel: string
  width: string
  enabled: boolean | null
  guest_ssid: string
  guest_on: boolean | null
}

export interface UiMessage {
  title: string
  detail: string
  time_unix: number
  read: boolean
}

export interface UiClient {
  name: string
  kind: string
  mac: string
  ip: string
  down_kbps: number
  up_kbps: number
  interface: string
  online: boolean
  internet_paused: boolean
  enable_priority: boolean
  unit_mac: string
}

export interface UiBlockedClient {
  name: string
  mac: string
  kind: string
}

export interface UiDhcpLease {
  name: string
  ip: string
  mac: string
  lease_time: string
}

export interface UiReservation {
  name: string
  ip: string
  mac: string
}

export interface UiPortForward {
  name: string
  protocol: string
  external_port: string
  internal_ip: string
  internal_port: string
  enabled: boolean | null
}

export interface UiFirmwareInfo {
  model: string
  hardware: string
  current_version: string
  new_version: string
  need_upgrade: boolean
}

export interface UiParentalProfile {
  name: string
  internet_blocked: boolean
  client_count: number
  filter_level: string
  time_limits_enabled: boolean
  bed_time_enabled: boolean
  off_time_enabled: boolean
}

export interface UiStaticRoute {
  name: string
  network: string
  mask: string
  gateway: string
  interface: string
  enabled: boolean | null
}

export interface UiSnapshot {
  status: string
  host: string
  error: string
  network_name: string
  mode: string
  internet: string
  wan: string
  gateway: string
  dns: string
  lan: string
  units: UiUnit[]
  units_reported: boolean
  clients: UiClient[]
  clients_reported: boolean
  client_filter: string
  cpu: number | null
  mem: number | null
  ssid: string
  guest: string
  iot: string
  mlo: string
  wifi_bands: UiWifiBand[]
  qos_down: number | null
  qos_up: number | null
  speedtest_label: string
  speed_down: number | null
  speed_up: number | null
  speed_ping: number | null
  speed_score: number | null
  speed_when_unix: number | null
  message_count: number
  messages_reported: boolean
  messages: UiMessage[]
  parental: string
  parental_profiles: UiParentalProfile[]
  parental_reported: boolean
  blocked_clients: UiBlockedClient[]
  blocked_clients_reported: boolean
  dhcp_leases: UiDhcpLease[]
  dhcp_leases_reported: boolean
  reservations: UiReservation[]
  reservations_reported: boolean
  port_forwarding: UiPortForward[]
  port_forwarding_reported: boolean
  ipv6: string
  doh: string
  upnp: string
  homeshield: string
  led_schedule: string
  wireless_link: string
  firmware_list: UiFirmwareInfo[]
  firmware_reported: boolean
  fast_roaming: string
  beamforming: string
  client_isolation: string
  reboot_schedule: string
  auto_update: string
  timezone: string
  lan_config: string
  dhcp_pool: string
  ddns: string
  iptv_vlan: string
  sip_alg: string
  mac_clone: string
  fixed_wan_port: string
  vpn_client: string
  internet_backup: string
  dpi_qos: string
  static_routes: UiStaticRoute[]
  static_routes_reported: boolean
  access_control: string
  access_control_list: UiBlockedClient[]
  access_control_list_reported: boolean
  network_quality: string
  family_time: string
  family_care: string
  pulled_at_unix: number | null
  sync_summary: string
  log: UiLogLine[]
}

export interface FoundUnit {
  ip: string
  ssid: string
}