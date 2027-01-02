use serde_json::Value;

use crate::state::NetData;

/// Hands the `result` of one read to its parser. `name` is the read's name in
/// `pydeco`. Returns false when no parser exists for it.
///
/// Order matters for three groups: the device list comes before the resource
/// and speed reads of the units, the client list before the client speeds, and
/// `wifi_bands_info` before `wifi_bands` and `mlo`.
pub fn apply_reply(net: &mut NetData, name: &str, reply: &Value) -> bool {
    match name {
        "system_info" => net.apply_tmp_system_info(reply),
        "device_list" => net.apply_device_list(reply),
        "device_resource_info" => net.apply_tmp_resource(reply),
        "device_list_speed" => net.apply_device_list_speed(reply),
        "client_list" => net.apply_client_list(reply),
        "client_list_speed" => net.apply_client_list_speed(reply),
        "wan_lan_status" => net.apply_tmp_wan_lan(reply),
        "operation_mode" => net.apply_tmp_mode(reply),
        "wifi_bands_info" => net.apply_tmp_wifi(reply),
        "wifi_bands" => net.apply_tmp_wifi(reply),
        "mlo" => net.apply_tmp_wifi(reply),
        "speedtest" => net.tmp.apply_speedtest(reply),
        "messages" => net.tmp.apply_messages(reply),
        "qos_bandwidth" => net.tmp.apply_qos(reply),
        "parental_controls" => net.tmp.apply_parental(reply),
        "blocked_list" => net.tmp.detail.apply_blocked_list(reply),
        "dhcp_leases" => net.tmp.detail.apply_dhcp_leases(reply),
        "reservations" => net.tmp.detail.apply_reservations(reply),
        "port_forwarding" => net.tmp.detail.apply_port_forwarding(reply),
        "ipv6" => net.tmp.detail.apply_ipv6(reply),
        "doh" => net.tmp.detail.apply_doh(reply),
        "upnp" => net.tmp.detail.apply_upnp(reply),
        "homeshield" => net.tmp.detail.apply_homeshield(reply),
        "led_schedule" => net.tmp.detail.apply_led_schedule(reply),
        "wireless_link" => net.tmp.detail.apply_wireless_link(reply),
        "firmware" => net.tmp.detail.apply_firmware(reply),
        "ieee_802_11r" => net.tmp.detail.apply_fast_roaming(reply),
        "beamforming" => net.tmp.detail.apply_beamforming(reply),
        "client_isolation" => net.tmp.detail.apply_client_isolation(reply),
        "reboot_schedule" => net.tmp.detail.apply_reboot_schedule(reply),
        "auto_update" => net.tmp.detail.apply_auto_update(reply),
        "timezone" => net.tmp.detail.apply_timezone(reply),
        "lan_ip" => net.tmp.detail.apply_lan_ip(reply),
        "dhcp_server" => net.tmp.detail.apply_dhcp_server(reply),
        "ddns" => net.tmp.detail.apply_ddns(reply),
        "iptv_vlan" => net.tmp.detail.apply_iptv_vlan(reply),
        "sip_alg" => net.tmp.detail.apply_sip_alg(reply),
        "mac_clone" => net.tmp.detail.apply_mac_clone(reply),
        "fixed_wan_port" => net.tmp.detail.apply_fixed_wan_port(reply),
        "static_routes" => net.tmp.detail.apply_static_routes(reply),
        "vpn_client_info" => net.tmp.detail.apply_vpn_client(reply),
        "internet_backup" => net.tmp.detail.apply_internet_backup(reply),
        "dpi_qos" => net.tmp.detail.apply_dpi_qos(reply),
        "network_quality" => net.tmp.detail.apply_network_quality(reply),
        "access_control_mode" => net.tmp.detail.apply_access_control_mode(reply),
        "access_control_white_list" => net.tmp.detail.apply_access_control_list(reply),
        "family_time" => net.tmp.detail.apply_family_time(reply),
        "monthly_report_switch" => net.tmp.detail.apply_monthly_report(reply),
        "eco_mode" => net.tmp.detail.apply_eco_mode(reply),
        // Read before a change, and shown nowhere.
        "system_routes" | "wifi_schedule" => {}
        "family_care" => net.tmp.detail.apply_family_care(reply),
        _ => return false,
    }
    true
}
