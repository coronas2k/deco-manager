//! The router requests this app may send.
//!
//! The router uses one number space for reads, changes and actions that start a
//! scan. Only reads whose reply a screen shows are listed, and two that are
//! only asked for before a change (`0x4298`, `0x43C2`). Numbers that nothing needs, that start a scan or test, or that return keys or account
//! data are left out.
//!
//! Two more are not on the list, because the protocol specification forbids
//! them: `0x4028` (router messages; reading them may mark them as read, WCT-162)
//! and `0x4301` (latest firmware list; recorded, but never to be sent, WCT-170).

/// A number that is not on the list of reads. It must not be sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("0x{0:04X} is not on the list of reads")]
pub struct NotARead(pub u16);

macro_rules! reads {
    ($($variant:ident = $code:literal, $name:literal;)+) => {
        /// One request that only reads. The transport accepts nothing else.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum Read {
            $($variant = $code,)+
        }

        impl Read {
            /// Every read, in number order.
            pub const ALL: &[Read] = &[$(Read::$variant,)+];

            /// Name used in the call record and in the recorded replies.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Read::$variant => $name,)+
                }
            }
        }
    };
}

reads! {
    SystemInfo = 0x4001, "system_info";
    WanLanStatus = 0x4004, "wan_lan_status";
    Ipv6 = 0x4006, "ipv6";
    WifiBandsInfo = 0x4009, "wifi_bands_info";
    DeviceList = 0x400F, "device_list";
    Speedtest = 0x4010, "speedtest";
    ClientList = 0x4012, "client_list";
    ClientListSpeed = 0x4014, "client_list_speed";
    BlockedList = 0x4018, "blocked_list";
    LedSchedule = 0x401A, "led_schedule";
    OperationMode = 0x40A0, "operation_mode";
    PortForwarding = 0x40B0, "port_forwarding";
    Reservations = 0x40C0, "reservations";
    Ddns = 0x40D0, "ddns";
    FastRoaming = 0x4208, "ieee_802_11r";
    IptvVlan = 0x420D, "iptv_vlan";
    LanIp = 0x4211, "lan_ip";
    DhcpServer = 0x4213, "dhcp_server";
    QosBandwidth = 0x4219, "qos_bandwidth";
    Beamforming = 0x421B, "beamforming";
    SipAlg = 0x421D, "sip_alg";
    MonthlyReportSwitch = 0x4222, "monthly_report_switch";
    MacClone = 0x4226, "mac_clone";
    DeviceListSpeed = 0x422F, "device_list_speed";
    DhcpLeases = 0x423D, "dhcp_leases";
    FixedWanPort = 0x4242, "fixed_wan_port";
    Upnp = 0x424A, "upnp";
    NetworkQuality = 0x4265, "network_quality";
    Homeshield = 0x4267, "homeshield";
    ParentalControls = 0x4270, "parental_controls";
    FamilyTime = 0x4278, "family_time";
    Timezone = 0x427C, "timezone";
    AutoUpdate = 0x427E, "auto_update";
    StaticRoutes = 0x4294, "static_routes";
    SystemRoutes = 0x4298, "system_routes";
    RebootSchedule = 0x42E0, "reboot_schedule";
    WifiBands = 0x42F0, "wifi_bands";
    ClientIsolation = 0x4302, "client_isolation";
    DeviceResourceInfo = 0x4317, "device_resource_info";
    WirelessLink = 0x4318, "wireless_link";
    FamilyCare = 0x4330, "family_care";
    VpnClientInfo = 0x4370, "vpn_client_info";
    DpiQos = 0x4378, "dpi_qos";
    Mlo = 0x43B0, "mlo";
    EcoMode = 0x43C0, "eco_mode";
    WifiSchedule = 0x43C2, "wifi_schedule";
    Doh = 0x43D0, "doh";
    InternetBackup = 0x43E0, "internet_backup";
    AccessControlMode = 0x4401, "access_control_mode";
    AccessControlList = 0x4403, "access_control_white_list";
}

impl Read {
    pub const fn code(self) -> u16 {
        self as u16
    }
}

impl TryFrom<u16> for Read {
    type Error = NotARead;

    fn try_from(code: u16) -> Result<Self, NotARead> {
        Read::ALL
            .iter()
            .copied()
            .find(|read| read.code() == code)
            .ok_or(NotARead(code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_is_sorted_and_free_of_duplicates() {
        assert!(Read::ALL.windows(2).all(|w| w[0].code() < w[1].code()));
        let mut names: Vec<_> = Read::ALL.iter().map(|r| r.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Read::ALL.len());
    }

    #[test]
    fn reads_convert_back_from_their_number() {
        for read in Read::ALL {
            assert_eq!(Read::try_from(read.code()), Ok(*read));
        }
    }

    /// Known changes of router settings.
    #[test]
    fn known_writes_are_refused() {
        for code in [
            0x424B, 0x43D1, 0x40C2, 0x40C1, 0x40D1, 0x43E1, 0x4007, 0x4008, 0x401B, 0x4216, 0x422A,
            0x4011, 0x43C6, 0x4038, 0x4204, 0x4209, 0x4263, 0x4264, 0x437E, 0x40C3, 0x4271, 0x4272,
            0x4273, 0x4274, 0x4277, 0x4279, 0x427A, 0x427B, 0x428D, 0x429D, 0x429F, 0x421A, 0x4379,
            0x437A, 0x40B1, 0x40B2, 0x40B3, 0x4243, 0x4402, 0x4404, 0x4405, 0x4407, 0x43BF, 0x4227,
            0x40A1, 0x4003, 0x4013, 0x4017, 0x4019, 0x4223, 0x4296, 0x4297, 0x4299, 0x43B1, 0x43C1,
            0x43C3,
        ] {
            assert_eq!(Read::try_from(code), Err(NotARead(code)), "0x{code:04X}");
        }
    }

    /// Numbers that look like reads but act, start a scan or return secrets.
    #[test]
    fn actions_and_secret_reads_are_refused() {
        for code in [
            0x0001, 0x4040, 0x4090, 0x4207, 0x4228, 0x4229, 0x424E, 0x424F, 0x4250, 0x4263, 0x4280,
            0x4369, 0x436A, 0x436D, 0x436E, 0x4380, 0x43BB, 0x43C6, 0x43D3, 0x43E2, 0x43EA, 0x401C,
            0x401E, 0x4028, 0x4301,
        ] {
            assert_eq!(Read::try_from(code), Err(NotARead(code)), "0x{code:04X}");
        }
    }

    #[test]
    fn refusal_names_the_number() {
        assert_eq!(
            NotARead(0x424F).to_string(),
            "0x424F is not on the list of reads"
        );
    }
}
