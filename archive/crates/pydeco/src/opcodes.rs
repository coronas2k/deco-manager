//! Registry of Deco business v2 opcodes, ported from `pydeco` v0.2.0
//! (`github.com/mthsg/pydeco`, MIT).
//!
//! Observed convention: a "base" opcode serves the GET `{"config_version": ...}`;
//! neighbouring opcodes serve writes `{"params": {...}}` (ADD/SET/MODIFY/REMOVE),
//! with response `{"error_code": 0}`. Writes marked `confirmed: true` were
//! observed in a live capture; others are inferred from the ADD/SET convention
//! or cross-checked against the Deco app's opcode table.
//!
//! Reads whose response was observed live (read-only emulator session of 25/10)
//! are listed in [`LIVE_CONFIRMED_READ`]; the Deco also pushes unsolicited
//! notifications ([`PUSH`], not requestable).

/// One-shot session allocation opcode; response is the raw 32-hex session token.
pub const OP_ALLOC: u16 = 0x0001;

/// Convenience constants for the common read/session opcodes.
pub mod op {
    /// One-shot session allocation; answer is the raw 32-hex token.
    pub const ALLOC: u16 = super::OP_ALLOC;
    /// System info: group, mode, working status (live-confirmed).
    pub const SYSTEM_INFO: u16 = 0x4001;
    /// WAN/LAN status (live-confirmed).
    pub const WAN_LAN: u16 = 0x4004;
    /// Radio info for 2.4/5/6 GHz (live-confirmed).
    pub const WIFI_BANDS_INFO: u16 = 0x4009;
    /// Deco units in the mesh (live-confirmed).
    pub const DEVICE_LIST: u16 = 0x400F;
    /// Last speed-test results (mapped, not seen in the 25/10 emulator pass).
    pub const SPEEDTEST: u16 = 0x4010;
    /// Connected clients (live-confirmed).
    pub const CLIENT_LIST: u16 = 0x4012;
    /// Message center: message_list (live-confirmed).
    pub const MESSAGES: u16 = 0x4028;
    /// Router/AP mode (live-confirmed).
    pub const OPERATION_MODE: u16 = 0x40A0;
    /// QoS bandwidth: upstream_bandwidth / downstream_bandwidth (live-confirmed).
    pub const QOS_BANDWIDTH: u16 = 0x4219;
    /// Parental controls: owner_list (live-confirmed).
    pub const PARENTAL: u16 = 0x4270;
    /// Wi-Fi band settings, including SSID (live-confirmed).
    pub const WIFI_BANDS: u16 = 0x42F0;
    /// Per-device CPU and memory. Filtered: `params.device_list`.
    pub const DEVICE_RESOURCE: u16 = 0x4317;
}

/// Metadata for a read (GET) opcode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ReadOp {
    pub name: &'static str,
    pub code: u16,
    pub category: &'static str,
    pub description: &'static str,
    pub result_keys: &'static [&'static str],
    pub writable: bool,
    pub confirmed_set: bool,
}

/// Metadata for an unsolicited push notification opcode sent by the Deco.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct PushOp {
    pub name: &'static str,
    pub code: u16,
    pub category: &'static str,
    pub description: &'static str,
    pub result_keys: &'static [&'static str],
}

/// Metadata for a write (SET/ADD/MODIFY/REMOVE) opcode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct WriteOp {
    pub name: &'static str,
    pub code: u16,
    pub confirmed: bool,
    pub params_hint: &'static str,
    pub doc: &'static str,
}

/// All 73 read (GET) opcodes from `pydeco` v0.2.0.
pub const READ: &[ReadOp] = &[
    // 0x4001 is a filtered read (params carry role/username), not a write: no confirmed_set.
    ReadOp {
        name: "system_info",
        code: 0x4001,
        category: "system",
        description: "System info: group, mode, components, status (filtered read)",
        result_keys: &[
            "group_data",
            "operation_mode",
            "component_list",
            "working_status",
        ],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "wan_lan_status",
        code: 0x4004,
        category: "network",
        description: "WAN/LAN status (IP, DNS, MTU, ping)",
        result_keys: &["wan", "lan"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "ipv6",
        code: 0x4006,
        category: "network",
        description: "IPv6 enable",
        result_keys: &["enable_ipv6"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "wifi_bands_info",
        code: 0x4009,
        category: "wifi",
        description: "Radio info (2.4/5/6 GHz)",
        result_keys: &["band5_1", "band6", "band2_4"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "device_list",
        code: 0x400F,
        category: "devices",
        description: "Deco units in the mesh",
        result_keys: &["device_list", "speed_diagnose"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "speedtest",
        code: 0x4010,
        category: "network",
        description: "Internet speed test results",
        result_keys: &[
            "down_speed",
            "up_speed",
            "ping_time",
            "last_speed_test_time",
        ],
        writable: false,
        confirmed_set: false,
    },
    // CLIENT_LIST_GET. Result keys inferred from the app's response convention.
    ReadOp {
        name: "client_list",
        code: 0x4012,
        category: "clients",
        description: "Client list (filterable)",
        result_keys: &["client_list", "max_count"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "client_list_speed",
        code: 0x4014,
        category: "clients",
        description: "Per-client throughput",
        result_keys: &["client_list_speed"],
        writable: false,
        confirmed_set: false,
    },
    // BLOCKED_LIST_GET — this opcode is NOT the client list.
    ReadOp {
        name: "blocked_list",
        code: 0x4018,
        category: "clients",
        description: "Blocked client list (BLOCKED_LIST_GET)",
        result_keys: &["client_list", "max_count"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "led_schedule",
        code: 0x401A,
        category: "system",
        description: "LED schedule / night mode",
        result_keys: &[
            "schedule",
            "enable",
            "enable_night_mode",
            "led_individual_control",
        ],
        writable: true,
        confirmed_set: false,
    },
    ReadOp {
        name: "messages",
        code: 0x4028,
        category: "system",
        description: "Notifications / messages",
        result_keys: &["message_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "iot_scan",
        code: 0x4040,
        category: "iot",
        description: "IoT device scan",
        result_keys: &["scan_status", "iot_client_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "rooms",
        code: 0x4050,
        category: "home",
        description: "Rooms / spaces",
        result_keys: &["space_count_max", "space_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "scenes",
        code: 0x4070,
        category: "automation",
        description: "Scenes",
        result_keys: &["scene_list", "action_count_max"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "tasks",
        code: 0x4080,
        category: "automation",
        description: "Scheduled tasks / automations",
        result_keys: &["task_list"],
        writable: false,
        confirmed_set: false,
    },
    // OPERATION_MODE_GET (the write is operation_mode_set 0x40A1)
    ReadOp {
        name: "operation_mode",
        code: 0x40A0,
        category: "network",
        description: "Router/AP mode",
        result_keys: &["mode", "modeList"],
        writable: true,
        confirmed_set: false,
    },
    ReadOp {
        name: "reservations",
        code: 0x40C0,
        category: "dhcp",
        description: "DHCP address reservations",
        result_keys: &["reservation_list"],
        writable: true,
        confirmed_set: false,
    },
    ReadOp {
        name: "ddns",
        code: 0x40D0,
        category: "network",
        description: "DDNS",
        result_keys: &["ddns_enable", "ddns_info"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "iptv_vlan",
        code: 0x420D,
        category: "network",
        description: "VLAN / IPTV",
        result_keys: &["vlan"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "lan_ip",
        code: 0x4211,
        category: "network",
        description: "LAN IP, mask, DNS",
        result_keys: &["lan_ip", "dns_server_ip"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "dhcp_server",
        code: 0x4213,
        category: "dhcp",
        description: "DHCP server (range, gateway)",
        result_keys: &["start_ip", "end_ip", "gateway"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "wps",
        code: 0x4215,
        category: "wifi",
        description: "WPS",
        result_keys: &["wps_list", "scanning_time"],
        writable: true,
        confirmed_set: false,
    },
    // 11R_GET
    ReadOp {
        name: "ieee_802_11r",
        code: 0x4208,
        category: "wifi",
        description: "802.11r fast roaming",
        result_keys: &["enable"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "qos_bandwidth",
        code: 0x4219,
        category: "network",
        description: "Bandwidth / QoS",
        result_keys: &["upstream_bandwidth", "downstream_bandwidth"],
        writable: false,
        confirmed_set: false,
    },
    // BEAMFORMING_GET / SIP_ALG_GET
    ReadOp {
        name: "beamforming",
        code: 0x421B,
        category: "wifi",
        description: "Beamforming",
        result_keys: &["enable"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "sip_alg",
        code: 0x421D,
        category: "network",
        description: "SIP ALG helper",
        result_keys: &["enable"],
        writable: false,
        confirmed_set: false,
    },
    // MONTHLY_REPORT_MGR_GET
    ReadOp {
        name: "monthly_report",
        code: 0x4222,
        category: "system",
        description: "Monthly report manager",
        result_keys: &["enable"],
        writable: false,
        confirmed_set: false,
    },
    // MAC_CLONE_GET
    ReadOp {
        name: "mac_clone",
        code: 0x4226,
        category: "network",
        description: "MAC clone settings",
        result_keys: &["clone_mode"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "dns_servers",
        code: 0x4228,
        category: "network",
        description: "DNS server selection",
        result_keys: &["type", "is_auto", "multi_server_list", "single_server_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "permissions",
        code: 0x4229,
        category: "system",
        description: "Permission profiles",
        result_keys: &["permission_profile", "manager_role_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "dhcp_leases",
        code: 0x423D,
        category: "dhcp",
        description: "Active DHCP leases",
        result_keys: &["client_lease"],
        writable: false,
        confirmed_set: false,
    },
    // FIXED_WAN_PORT_GET — NOT port forwarding (port forwarding = 0x40B0..0x40B3).
    ReadOp {
        name: "fixed_wan_port",
        code: 0x4242,
        category: "network",
        description: "Fixed WAN port selection (FIXED_WAN_PORT_GET)",
        result_keys: &["fixed_wan_port", "linked_port", "port_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "upnp",
        code: 0x424A,
        category: "network",
        description: "UPnP",
        result_keys: &["enable"],
        writable: true,
        confirmed_set: true,
    },
    // PORT_FORWARDING_LIST_GET
    ReadOp {
        name: "port_forwarding",
        code: 0x40B0,
        category: "network",
        description: "Port forwarding rules (PORT_FORWARDING_LIST_GET)",
        result_keys: &["port_forwarding_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "homeshield",
        code: 0x4267,
        category: "security",
        description: "HomeShield (IoT/intrusion/web protection)",
        result_keys: &["iot_protection", "intrusion_prevention", "web_protection"],
        writable: false,
        confirmed_set: false,
    },
    // AVIRA_SCAN_STOP_SET neighbour; 0x4265 returns the scan result.
    ReadOp {
        name: "network_quality",
        code: 0x4265,
        category: "network",
        description: "Network quality scan result",
        result_keys: &["network_quality"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "parental_controls",
        code: 0x4270,
        category: "security",
        description: "Parental controls (owners, lists)",
        result_keys: &["owner_list", "black_list_max_count"],
        writable: false,
        confirmed_set: false,
    },
    // FAMILY_TIME_GET (the pause write is family_time_set 0x4279).
    ReadOp {
        name: "family_time",
        code: 0x4278,
        category: "security",
        description: "Parental pause / family time state (FAMILY_TIME_GET)",
        result_keys: &["end_timestamp", "client_list", "enable", "remaining_time"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "timezone",
        code: 0x427C,
        category: "system",
        description: "Time zone",
        result_keys: &["tz_region", "time", "timezone"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "auto_update",
        code: 0x427E,
        category: "system",
        description: "Automatic firmware update",
        result_keys: &["enable_auto_update"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "app_block_list",
        code: 0x428B,
        category: "security",
        description: "App block list (paginated)",
        result_keys: &["app_block_list"],
        writable: false,
        confirmed_set: false,
    },
    // CLOUD_SERVICE_STATE_CHECK: seen in capture as a plain GET.
    ReadOp {
        name: "cloud_service_state_check",
        code: 0x428F,
        category: "system",
        description: "Cloud service state check",
        result_keys: &[],
        writable: false,
        confirmed_set: false,
    },
    // MAC_CLONE_CLIENT_LIST_GET — read-only.
    ReadOp {
        name: "mac_clone_client_list",
        code: 0x4293,
        category: "security",
        description: "MAC clone client list (MAC_CLONE_CLIENT_LIST_GET)",
        result_keys: &["client_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "static_routes",
        code: 0x4294,
        category: "network",
        description: "Static routes",
        result_keys: &["route_static_list", "max_count"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "system_routes",
        code: 0x4298,
        category: "network",
        description: "System routing table",
        result_keys: &["route_system_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "reboot_schedule",
        code: 0x42E0,
        category: "system",
        description: "Scheduled reboot",
        result_keys: &["enable", "setting"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "wifi_bands",
        code: 0x42F0,
        category: "wifi",
        description: "Wi-Fi band settings",
        result_keys: &["band5", "band6", "band2_4"],
        writable: false,
        confirmed_set: false,
    },
    // DEVICE_LED_CATEGORY_GET
    ReadOp {
        name: "device_led_category",
        code: 0x42F7,
        category: "system",
        description: "LED category per device",
        result_keys: &[],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "firmware",
        code: 0x4301,
        category: "system",
        description: "Available firmware",
        result_keys: &["fw_list"],
        writable: false,
        confirmed_set: false,
    },
    // CLIENT_ISOLATION_GET
    ReadOp {
        name: "client_isolation",
        code: 0x4302,
        category: "wifi",
        description: "Client isolation",
        result_keys: &["enable"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "time_machine",
        code: 0x432B,
        category: "automation",
        description: "Scheduled profiles (time machine)",
        result_keys: &["time_machine_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "wireless_link",
        code: 0x4318,
        category: "wifi",
        description: "Wireless link (backhaul) status",
        result_keys: &["band2_4"],
        writable: false,
        confirmed_set: false,
    },
    // DEVICE_RESOURCE_INFO_GET; filtered read: params {"device_list": [{"device_id": str}]}.
    ReadOp {
        name: "device_resource_info",
        code: 0x4317,
        category: "devices",
        description: "Per-device resource info (filtered)",
        result_keys: &[],
        writable: false,
        confirmed_set: false,
    },
    // DEVICE_LIST_SPEED_GET; filtered read, same params shape as 0x4317.
    ReadOp {
        name: "device_list_speed",
        code: 0x422F,
        category: "clients",
        description: "Per-device speed query (filtered)",
        result_keys: &[],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "vpn_client_info",
        code: 0x4370,
        category: "network",
        description: "VPN client info (VPN_CLIENT_INFO_GET)",
        result_keys: &["enable", "client_access", "server_setting"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "dpi_qos",
        code: 0x4378,
        category: "network",
        description: "QoS / DPI (per-app bandwidth)",
        result_keys: &["most_used_apps", "dpi_qos_mode_info", "upstream_bandwidth"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "privacy_policy",
        code: 0x4385,
        category: "system",
        description: "Accepted privacy policies",
        result_keys: &["accepted_pp_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "usb_scan",
        code: 0x4380,
        category: "usb",
        description: "USB scan",
        result_keys: &["scan_time"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "usb_devices",
        code: 0x4381,
        category: "usb",
        description: "Connected USB devices",
        result_keys: &["usb_device_list", "state"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "usb_sharing",
        code: 0x4383,
        category: "usb",
        description: "USB sharing servers (media/Samba)",
        result_keys: &["authentication", "server_list"],
        writable: false,
        confirmed_set: false,
    },
    // TSS_DEVICE_LIST_GET
    ReadOp {
        name: "tss_device_list",
        code: 0x43BB,
        category: "system",
        description: "TSS device list",
        result_keys: &[],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "mlo",
        code: 0x43B0,
        category: "wifi",
        description: "Multi-Link Operation (Wi-Fi 7)",
        result_keys: &["mlo", "config_spec"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "cameras",
        code: 0x43BE,
        category: "home",
        description: "Cameras (local/home mode)",
        result_keys: &["local_only_mode", "home_mode"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "doh",
        code: 0x43D0,
        category: "security",
        description: "Secure DNS (DoH)",
        result_keys: &["enable", "config"],
        writable: true,
        confirmed_set: true,
    },
    // DOH_DOT_SERVER_TEST
    ReadOp {
        name: "doh_dot_server_test",
        code: 0x43D3,
        category: "security",
        description: "DoH/DoT server reachability test",
        result_keys: &[],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "internet_backup",
        code: 0x43E0,
        category: "network",
        description: "Internet backup access (enable, client_access, hotspot_list, speed_limit)",
        result_keys: &["enable", "client_access", "hotspot_list", "speed_limit"],
        writable: true,
        confirmed_set: true,
    },
    ReadOp {
        name: "vpn_discover",
        code: 0x43E2,
        category: "network",
        description: "VPN client discovery",
        result_keys: &["hotspot_list", "max_discover_time"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "vpn_config",
        code: 0x4360,
        category: "network",
        description: "VPN server configuration",
        result_keys: &["vpn_server", "server_config", "server_list"],
        writable: false,
        confirmed_set: false,
    },
    ReadOp {
        name: "family_care",
        code: 0x4330,
        category: "security",
        description: "Family care / HomeShield parental",
        result_keys: &["family_care"],
        writable: false,
        confirmed_set: false,
    },
    // ACCESS_CONTROL_MODE_GET (the write is access_control_mode_set 0x4402)
    ReadOp {
        name: "access_control_mode",
        code: 0x4401,
        category: "security",
        description: "Access control mode, guest access, new-device notify",
        result_keys: &[
            "access_control_mode",
            "guest_network_access",
            "new_device_notify",
        ],
        writable: false,
        confirmed_set: false,
    },
    // ACCESS_CONTROL_WHITE_LIST_GET
    ReadOp {
        name: "access_control_white_list",
        code: 0x4403,
        category: "security",
        description: "Access control client list (white or block list)",
        result_keys: &["client_list", "max_count"],
        writable: false,
        confirmed_set: false,
    },
    // APPLY_LIST_GET (per-client internet on/off state)
    ReadOp {
        name: "access_control_apply_list",
        code: 0x4406,
        category: "security",
        description: "Per-client internet access state (apply list)",
        result_keys: &["client_list", "max_count"],
        writable: false,
        confirmed_set: false,
    },
    // CAMERA_SECURITY_BLOCKED_PERIOD_GET — read-only; write is camera_security_set 0x43BF.
    ReadOp {
        name: "blocked_period",
        code: 0x43C4,
        category: "security",
        description: "Camera blocked time periods (read-only)",
        result_keys: &["blocked_period"],
        writable: false,
        confirmed_set: false,
    },
];

/// All 66 read opcodes whose response was observed live (read-only emulator session of 25/10).
///
/// `READ` codes absent from this set: `speedtest` (`0x4010`), `wps` (`0x4215`),
/// `dns_servers` (`0x4228`), `system_routes` (`0x4298`), `vpn_config` (`0x4360`),
/// `vpn_discover` (`0x43E2`), `access_control_apply_list` (`0x4406`).
pub const LIVE_CONFIRMED_READ: &[u16] = &[
    0x4001, 0x4004, 0x4006, 0x4009, 0x400F, 0x4012, 0x4014, 0x4018, 0x401A, 0x4028, 0x4040, 0x4050,
    0x4070, 0x4080, 0x40A0, 0x40B0, 0x40C0, 0x40D0, 0x4208, 0x420D, 0x4211, 0x4213, 0x4219, 0x421B,
    0x421D, 0x4222, 0x4226, 0x4229, 0x422F, 0x423D, 0x4242, 0x424A, 0x4265, 0x4267, 0x4270, 0x4278,
    0x427C, 0x427E, 0x428B, 0x428F, 0x4293, 0x4294, 0x42E0, 0x42F0, 0x42F7, 0x4301, 0x4302, 0x4317,
    0x4318, 0x432B, 0x4330, 0x4370, 0x4378, 0x4380, 0x4381, 0x4383, 0x4385, 0x43B0, 0x43BB, 0x43BE,
    0x43C4, 0x43D0, 0x43D3, 0x43E0, 0x4401, 0x4403,
];

/// Unsolicited push notifications sent by the Deco (not requestable).
pub const PUSH: &[PushOp] = &[PushOp {
    name: "client_notify",
    code: 0x4015,
    category: "clients",
    description: "Per-client event pushed by the Deco (join/leave/change)",
    result_keys: &["mac"],
}];

/// All 45 write (SET/ADD/MODIFY/REMOVE) opcodes from `pydeco` v0.2.0.
pub const WRITE: &[WriteOp] = &[
    // CONFIRMED from capture (params are the real ones)
    WriteOp {
        name: "upnp_set",
        code: 0x424B,
        confirmed: true,
        params_hint: "{enable: bool}",
        doc: "Enable/disable UPnP",
    },
    WriteOp {
        name: "doh_set",
        code: 0x43D1,
        confirmed: true,
        params_hint: "{enable: bool}",
        doc: "Enable/disable secure DNS (DoH)",
    },
    WriteOp {
        name: "reservation_modify",
        code: 0x40C2,
        confirmed: true,
        params_hint: "{ip: str, mac: str, original_ip: str, original_mac: str}",
        doc: "Modify an existing DHCP reservation",
    },
    WriteOp {
        name: "reservation_add",
        code: 0x40C1,
        confirmed: true,
        params_hint: "{reservation_list: [{ip: str, mac: str}]}",
        doc: "Add one or more DHCP reservations",
    },
    WriteOp {
        name: "ddns_set",
        code: 0x40D1,
        confirmed: true,
        params_hint: "{ddns_status: bool, mode: str, domain_name: str, connection_status: str}",
        doc: "Configure DDNS (e.g. TP-Link DDNS)",
    },
    WriteOp {
        name: "internet_backup_set",
        code: 0x43E1,
        confirmed: true,
        params_hint: "{enable: bool, speed_limit: dict}",
        doc: "Enable/configure Internet backup access and its speed limit",
    },
    WriteOp {
        name: "ipv6_set",
        code: 0x4007,
        confirmed: true,
        params_hint: "{enable_ipv6: bool, wan: dict, lan: dict}",
        doc: "Configure IPv6 / IPv6 WAN and LAN (assigned_type)",
    },
    WriteOp {
        name: "guest_network_set",
        code: 0x4008,
        confirmed: true,
        params_hint: "{band2_4: dict, band5_1: dict, band6: dict}",
        doc: "Configure the guest network (per band: SSID, limit, duration)",
    },
    WriteOp {
        name: "led_set",
        code: 0x401B,
        confirmed: true,
        params_hint: "{enable: bool, led_individual_control: bool}",
        doc: "Turn the unit LEDs on/off",
    },
    WriteOp {
        name: "wps_set",
        code: 0x4216,
        confirmed: true,
        params_hint: "{wps_list: [dict]}",
        doc: "Start/stop WPS pairing",
    },
    WriteOp {
        name: "manager_roles_set",
        code: 0x422A,
        confirmed: true,
        params_hint: "{manager_role_list: [dict]}",
        doc: "Set manager roles (network/iot/client manager)",
    },
    WriteOp {
        name: "dns_servers_set",
        code: 0x4011,
        confirmed: true,
        params_hint: "{is_auto: bool, type: str, select_server_id_list: [str]}",
        doc: "Select DNS/speed-test servers",
    },
    // HOMESHIELD_FEATURES_SET — confirmed live (25/10 background sync)
    WriteOp {
        name: "homeshield_features_set",
        code: 0x43C6,
        confirmed: true,
        params_hint: "{features: dict}",
        doc: "Toggle HomeShield features (auc_secure, lib_auc, safe_things)",
    },
    // ACCOUNT_MODIFY — SENSITIVE: payload carries account credentials; never log it.
    WriteOp {
        name: "account_modify",
        code: 0x4038,
        confirmed: true,
        params_hint: "{cloud_account: {email: str, password: str}}",
        doc: "Change the cloud account (sensitive: contains credentials)",
    },
    // ENV_VAR_SYNC; capture: {"lang": "EN_US"}
    WriteOp {
        name: "env_var_sync",
        code: 0x4204,
        confirmed: true,
        params_hint: "{lang: str}",
        doc: "Sync environment variables (observed: app language, e.g. \"EN_US\")",
    },
    // 11R_SET; capture: {"enable": true}
    WriteOp {
        name: "ieee_802_11r_set",
        code: 0x4209,
        confirmed: true,
        params_hint: "{enable: bool}",
        doc: "Enable/disable 802.11r fast roaming",
    },
    // AVIRA_SCAN_START_SET / AVIRA_SCAN_STOP_SET
    WriteOp {
        name: "avira_scan_start",
        code: 0x4263,
        confirmed: true,
        params_hint: "{scan_type: [str]}",
        doc: "Start a network scan (scan_type: \"network_quality\" or \"network_security\")",
    },
    WriteOp {
        name: "avira_scan_stop",
        code: 0x4264,
        confirmed: true,
        params_hint: "{scan_type: [str]}",
        doc: "Stop a running network scan (same params as start)",
    },
    // DATA_ANALYSIS_SET; capture: {"enable": false}
    WriteOp {
        name: "data_analysis_set",
        code: 0x437E,
        confirmed: true,
        params_hint: "{enable: bool}",
        doc: "Enable/disable data analysis (privacy)",
    },
    // INFERRED from the GET=base / ADD=+1 / MODIFY=+2 / REMOVE=+3 pattern
    WriteOp {
        name: "reservation_remove",
        code: 0x40C3,
        confirmed: false,
        params_hint: "{mac: str}",
        doc: "(inferred) Remove a DHCP reservation",
    },
    // Inferred from the app's opcode table — Parental controls "At Home"
    WriteOp {
        name: "parental_owner_add",
        code: 0x4271,
        confirmed: false,
        params_hint: "{owner_id: str, internet_blocked: bool, app_block: dict, dpi_app_limit: dict, bed_time: dict, off_time: dict, time_limits: dict, website_list: [str], youtube_restricted: bool, safe_search: bool}",
        doc: "Create a parental profile",
    },
    WriteOp {
        name: "parental_owner_remove",
        code: 0x4272,
        confirmed: false,
        params_hint: "{owner_list: [str]}",
        doc: "Remove parental profile(s) by owner id",
    },
    WriteOp {
        name: "parental_owner_modify",
        code: 0x4273,
        confirmed: false,
        params_hint: "{owner_id: str, internet_blocked: bool, app_block: dict, dpi_app_limit: dict, bed_time: dict, off_time: dict, time_limits: dict, website_list: [str], youtube_restricted: bool, safe_search: bool}",
        doc: "Edit a parental profile",
    },
    WriteOp {
        name: "parental_owner_bonus_add",
        code: 0x4274,
        confirmed: false,
        params_hint: "{owner_id: str, bypass_time: int}",
        doc: "Grant bonus time to a parental profile",
    },
    WriteOp {
        name: "parental_ignore_owner_request",
        code: 0x4277,
        confirmed: false,
        params_hint: "{owner_id: str, type: str}",
        doc: "Dismiss a child access request",
    },
    WriteOp {
        name: "family_time_set",
        code: 0x4279,
        confirmed: false,
        params_hint: "{client_list: [str], enable: bool, time: int, end_timestamp: int, remaining_time: int}",
        doc: "Pause/resume internet for parental profiles",
    },
    WriteOp {
        name: "family_whitelist_add",
        code: 0x427A,
        confirmed: false,
        params_hint: "{owner_id: str}",
        doc: "Always-allowed sites: add owner",
    },
    WriteOp {
        name: "family_whitelist_remove",
        code: 0x427B,
        confirmed: false,
        params_hint: "{owner_id: str}",
        doc: "Always-allowed sites: remove owner",
    },
    WriteOp {
        name: "dpi_app_limit_add",
        code: 0x428D,
        confirmed: false,
        params_hint: "{owner_id: str, dpi_app_limit: {limit_list: [dict]}}",
        doc: "Add per-app time limits to a parental profile",
    },
    WriteOp {
        name: "dpi_app_limit_modify",
        code: 0x429D,
        confirmed: false,
        params_hint: "{owner_id: str, dpi_app_limit: {limit_list: [dict]}}",
        doc: "Edit per-app time limits",
    },
    WriteOp {
        name: "dpi_app_limit_remove",
        code: 0x429F,
        confirmed: false,
        params_hint: "{owner_id: str, dpi_app_limit_id_list: [int]}",
        doc: "Remove per-app time limits",
    },
    // QoS bandwidth
    WriteOp {
        name: "qos_bandwidth_set",
        code: 0x421A,
        confirmed: false,
        params_hint: "{bandwidth_mode: str, downstream_bandwidth: int, upstream_bandwidth: int, network_services: [str]}",
        doc: "Set QoS bandwidth mode and up/down rates",
    },
    // DPI QoS per app
    WriteOp {
        name: "dpi_qos_info_set",
        code: 0x4379,
        confirmed: false,
        params_hint: "{dpi_qos_mode_info: [dict], downstream_bandwidth: int, upstream_bandwidth: int}",
        doc: "Set per-app DPI QoS modes and bandwidth",
    },
    WriteOp {
        name: "dpi_qos_mode_item_remove",
        code: 0x437A,
        confirmed: false,
        params_hint: "{dpi_qos_mode_id_list: [str]}",
        doc: "Remove DPI QoS mode items",
    },
    // Port forwarding
    WriteOp {
        name: "port_forwarding_add",
        code: 0x40B1,
        confirmed: false,
        params_hint: "{port_forwarding_id: str, external_ip: str, external_port: str, external_subnet: str, internal_ip: str, internal_port: str, protocol: str, service_name: str, service_type: str}",
        doc: "Add a port forwarding rule",
    },
    WriteOp {
        name: "port_forwarding_modify",
        code: 0x40B2,
        confirmed: false,
        params_hint: "{port_forwarding_id: str, external_ip: str, external_port: str, external_subnet: str, internal_ip: str, internal_port: str, protocol: str, service_name: str, service_type: str}",
        doc: "Modify a port forwarding rule",
    },
    WriteOp {
        name: "port_forwarding_delete",
        code: 0x40B3,
        confirmed: false,
        params_hint: "{port_forwarding_id: str}",
        doc: "Delete a port forwarding rule",
    },
    // Fixed WAN port — touches the WAN
    WriteOp {
        name: "fixed_wan_port_set",
        code: 0x4243,
        confirmed: false,
        params_hint: "{fixed_wan_port: int, linked_port: int, port_list: [dict], type: str, is_iptv: bool, ethernet_physical_speed: int}",
        doc: "Select the fixed WAN port (be careful)",
    },
    // Access control
    WriteOp {
        name: "access_control_mode_set",
        code: 0x4402,
        confirmed: false,
        params_hint: "{access_control_mode: str, guest_network_access: bool, new_device_notify: bool}",
        doc: "Set access control mode (\"block_list\"|\"white_list\"), guest access, notify",
    },
    WriteOp {
        name: "access_control_white_list_add",
        code: 0x4404,
        confirmed: false,
        params_hint: "{client_list: [dict]}",
        doc: "Add clients to the access-control list ({mac, name, client_type})",
    },
    WriteOp {
        name: "access_control_white_list_remove",
        code: 0x4405,
        confirmed: false,
        params_hint: "{client_list: [str]}",
        doc: "Remove clients (MACs) from the access-control list",
    },
    WriteOp {
        name: "access_control_apply_list_set",
        code: 0x4407,
        confirmed: false,
        params_hint: "{client_list: [str], enable: bool}",
        doc: "Per-client internet on/off (apply list)",
    },
    // Camera security (CAMERA_SECURITY_SET = 0x43BF; 0x4347 is HY_BAND_SEARCH_STOP)
    WriteOp {
        name: "camera_security_set",
        code: 0x43BF,
        confirmed: false,
        params_hint: "{home_mode: dict, local_only_mode: dict}",
        doc: "Camera security: block cameras by mode/schedule",
    },
    // MAC clone
    WriteOp {
        name: "mac_clone_set",
        code: 0x4227,
        confirmed: false,
        params_hint: "{clone_mode: str}",
        doc: "Set MAC clone mode",
    },
    // CRITICAL: switching the operation mode can cut access to the Deco.
    // 0x40A1 is OPERATION_MODE_SET (0x40A2 is OPERATION_MODE_BACKUP_SET, unmapped).
    WriteOp {
        name: "operation_mode_set",
        code: 0x40A1,
        confirmed: false,
        params_hint: "{mode: str}",
        doc: "(critical) Switch operation mode — mode: \"Router\"|\"AP\"|\"LTE\"|\"Repeater\"|\"DSL_Modem\"|\"3G4G_Router\"|\"Mobile_5G\"|\"DSL_Bridge\"|\"EWAN_Bridge\"|\"Mobile_Bridge\"",
    },
];

/// Look up a read opcode by registry name.
pub fn read_by_name(name: &str) -> Option<&'static ReadOp> {
    READ.iter().find(|op| op.name == name)
}

/// Look up a write opcode by registry name.
pub fn write_by_name(name: &str) -> Option<&'static WriteOp> {
    WRITE.iter().find(|op| op.name == name)
}

/// Look up a push opcode by registry name.
pub fn push_by_name(name: &str) -> Option<&'static PushOp> {
    PUSH.iter().find(|op| op.name == name)
}

/// Look up a registry name by numeric opcode across `READ`, `WRITE`, and `PUSH`.
pub fn name_by_code(code: u16) -> Option<&'static str> {
    if let Some(r) = READ.iter().find(|op| op.code == code) {
        return Some(r.name);
    }
    if let Some(w) = WRITE.iter().find(|op| op.code == code) {
        return Some(w.name);
    }
    if let Some(p) = PUSH.iter().find(|op| op.code == code) {
        return Some(p.name);
    }
    None
}

/// True if `code` was observed live in the read-only emulator session.
pub fn is_live_confirmed_read(code: u16) -> bool {
    LIVE_CONFIRMED_READ.contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn read_codes_unique() {
        assert_eq!(READ.len(), 73);
        let codes: HashSet<u16> = READ.iter().map(|op| op.code).collect();
        assert_eq!(codes.len(), READ.len(), "duplicate opcode in READ");
        let names: HashSet<&str> = READ.iter().map(|op| op.name).collect();
        assert_eq!(names.len(), READ.len(), "duplicate name in READ");
    }

    #[test]
    fn write_codes_unique() {
        assert_eq!(WRITE.len(), 45);
        let codes: HashSet<u16> = WRITE.iter().map(|op| op.code).collect();
        assert_eq!(codes.len(), WRITE.len(), "duplicate opcode in WRITE");
        let names: HashSet<&str> = WRITE.iter().map(|op| op.name).collect();
        assert_eq!(names.len(), WRITE.len(), "duplicate name in WRITE");
    }

    #[test]
    fn push_codes_unique_and_disjoint() {
        let push_codes: HashSet<u16> = PUSH.iter().map(|op| op.code).collect();
        assert_eq!(push_codes.len(), PUSH.len(), "duplicate opcode in PUSH");
        let read_codes: HashSet<u16> = READ.iter().map(|op| op.code).collect();
        let write_codes: HashSet<u16> = WRITE.iter().map(|op| op.code).collect();
        assert!(
            push_codes.is_disjoint(&read_codes),
            "push opcode also in READ"
        );
        assert!(
            push_codes.is_disjoint(&write_codes),
            "push opcode also in WRITE"
        );
    }

    #[test]
    fn no_code_shared_between_read_and_write() {
        let read_codes: HashSet<u16> = READ.iter().map(|op| op.code).collect();
        let write_codes: HashSet<u16> = WRITE.iter().map(|op| op.code).collect();
        let overlap: Vec<u16> = read_codes.intersection(&write_codes).copied().collect();
        assert!(
            overlap.is_empty(),
            "opcodes present in both READ and WRITE: {overlap:?}"
        );
    }

    #[test]
    fn name_by_code_covers_read_write_push() {
        for r in READ {
            assert_eq!(name_by_code(r.code), Some(r.name));
        }
        for w in WRITE {
            assert_eq!(name_by_code(w.code), Some(w.name));
        }
        for p in PUSH {
            assert_eq!(name_by_code(p.code), Some(p.name));
        }
        assert_eq!(name_by_code(0xFFFF), None);
    }

    #[test]
    fn confirmed_writes_have_params_hint() {
        for w in WRITE {
            if w.confirmed {
                assert!(
                    !w.params_hint.is_empty(),
                    "confirmed write without params_hint: {}",
                    w.name
                );
            }
        }
    }

    #[test]
    fn live_confirmed_reads_exist() {
        assert_eq!(LIVE_CONFIRMED_READ.len(), 66);
        let live: HashSet<u16> = LIVE_CONFIRMED_READ.iter().copied().collect();
        assert_eq!(
            live.len(),
            LIVE_CONFIRMED_READ.len(),
            "duplicate code in LIVE_CONFIRMED_READ"
        );
        let read_codes: HashSet<u16> = READ.iter().map(|op| op.code).collect();
        for &code in LIVE_CONFIRMED_READ {
            assert!(
                read_codes.contains(&code),
                "live-confirmed code 0x{code:04x} not in READ"
            );
            assert!(is_live_confirmed_read(code));
        }
    }

    #[test]
    fn client_notify_push() {
        let p = push_by_name("client_notify").expect("client_notify in PUSH");
        assert_eq!(p.code, 0x4015);
        assert_eq!(name_by_code(0x4015), Some("client_notify"));
    }

    #[test]
    fn known_corrections() {
        assert_eq!(read_by_name("fixed_wan_port").unwrap().code, 0x4242);
        assert_eq!(read_by_name("port_forwarding").unwrap().code, 0x40B0);
        assert_eq!(
            read_by_name("access_control_white_list").unwrap().code,
            0x4403
        );
        assert_eq!(read_by_name("family_time").unwrap().code, 0x4278);
        assert_eq!(write_by_name("family_time_set").unwrap().code, 0x4279);
        assert_eq!(write_by_name("operation_mode_set").unwrap().code, 0x40A1);
        assert!(!read_by_name("system_info").unwrap().confirmed_set);
        assert_eq!(read_by_name("mac_clone_client_list").unwrap().code, 0x4293);
        assert_eq!(read_by_name("blocked_list").unwrap().code, 0x4018);
        assert_eq!(read_by_name("client_list").unwrap().code, 0x4012);
    }
}
