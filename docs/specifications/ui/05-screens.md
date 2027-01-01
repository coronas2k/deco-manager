# 05. Screens

Component IDs (C-##) refer to [04](04-components.md). Requirement IDs (UI-###) refer to [06](06-accessibility-and-testing.md). Field tables are in display order. The drawings show the desktop layout; [03](03-layout-and-navigation.md#phone-layout) says what changes on phones. Fields, wording and order are the same.

Rules for every screen:

- "Row" means ValueRow (C-05). A single string value is shown exactly as received; empty becomes "Not reported".
- The connection state comes from `connectionView` in [03](03-layout-and-navigation.md#state-function), which reads `snap.status`. It behaves the same everywhere, so it is defined once here and not repeated per screen.

| State | Data screens (all except Connection and About) |
|---|---|
| Signed out | EmptyState "Not connected" replaces the content |
| Connecting, no data | LoadingRows. With data: keep it |
| Connected, Refreshing | Normal content |
| Stale | Content plus warn banner |
| Failed, with data | Content plus danger banner |
| Failed, no data | Danger banner plus EmptyState "No data yet" |
| Locked, paused, waiting, not reachable, identity changed, unsupported | Banner from C-14, plus content if there is data. Unsupported never has data |

While the state is Failed, Stale, or one of those in the last row, live rates are old: Overview changes its verdict (below), and rates stay visible because the banner gives their time.

## Router or access point

Requirements: UI-120 to UI-122.

A Deco works as the router of the home, or as an access point behind another router (`snap.mode`). As an access point it gives out no addresses and filters nothing, but it still answers the questions about that, with "Off", nothing, or values from its time as a router. Those values are wrong for the home, so the app does not show them. `isAccessPoint` in `src/lib/mode.ts` decides for every screen; it knows "AP" and everything with "access" in it. **Any other mode, also an empty one, shows everything.**

| Screen | Left out as an access point | Stays |
|---|---|---|
| Overview | Internet address | everything else; Mode says "Access point", caption "Your main router does the routing" |
| Wi-Fi | Client Isolation | networks, bands, Fast Roaming, Beamforming |
| Internet | WAN, IPv6, Secure DNS, MAC Clone, IPTV / VLAN, DDNS, "Traffic and backup" | Status, Fixed WAN Port, Last speed test; Gateway and DNS only if the Deco reports them. The section is called "WAN port" |
| Local network | LAN IP, DHCP Pool, UPnP, SIP ALG, all four tables | section "Access point" with "Deco address", the IP of the main Deco |
| Security | HomeShield, Family, Parental profiles | Network Quality, Access control, both lists |
| About | the switches it does not have, under "Writes" | |

Each of these screens except Overview and About ends with a section "Done by your main router", which names what was left out. So nothing disappears without a word. A row with a switch stays while a change of it waits for the user, because only that row can clear it.

Sources, read on 2027-01-01:

- TP-Link's table of both modes, [FAQ 2399](https://www.tp-link.com/us/support/faq/2399/): only as a router: HomeShield, parental control, QoS, IPv4, IPv6, LAN IP, DHCP server, MAC clone, IPTV/VLAN, address reservation, port forwarding, DDNS, SIP ALG, UPnP, VPN, static routing, device isolation. In both modes: speed test, network optimization, block list, fast roaming, beamforming, LED control, IoT network, reboot schedule.
- [FAQ 1842](https://www.tp-link.com/us/support/faq/1842/): as an access point, the main router gives out the addresses.
- [Deco App Guide, firmware 1.12](https://static.tp-link.com/upload/manual/2025/202501/20250108/1910013892_Deco%20App%20User%20Guide_FW1.12.0.pdf): "NAT, Parental Controls, QoS, Device Isolation, and Connection Alerts are not supported in this mode".
- Our own conclusion, because no page names them: Secure DNS and Internet Backup belong to the router, and Fixed WAN Port and Access Control stay.

## Overview

Requirements: UI-101 to UI-110.

```
960 x 640 (content 704)
Overview                                (o) Connected  Updated 18:30:00  @
--------------------------------------------------------------------------
(o) Internet is online
    Decos 3/3 online · Clients 3/4 online · 1 update available

Download           Upload
128 Mbps           8.4 Mbps            Main Deco, now
--------------------------------------------------------------------------
 (globe)------(deco 1)------(deco 1)------(deco 1)
 Internet     3rd Floor     First Floor   Outside
 Online       Main          Strong link   Medium link
--------------------------------------------------------------------------
Internet address                               Dynamic IP · 203.0.113.42
--------------------------------------------------------------------------
Online clients 3                                              All clients
[pc] Workstation                                              v 6.4 Mbps
     Wired · 3rd Floor                                        ^ 950 kbps
...  (5 rows at most)
Details
Network                                                          HomeMesh
Mode                                                               Router
...
```

```
1280 and wider: two columns, gap 48
+---------------- 1fr ----------------+   +--- clamp(340, 38%, 440) ---+
| verdict, metrics, map, address      |   | Online clients  (10 rows)  |
| Details                             |   |                            |
+-------------------------------------+   +----------------------------+
```

Source order is: summary block, Online clients, Details. The wide layout places the clients block in the second column, spanning both rows, so reading order and focus order stay the same.

**Verdict** (heading, dot 10px). First match wins.

| Condition | Dot | Sentence |
|---|---|---|
| State is Stale, Failed, or a reason to stay away from the router, and `snap.internet` is `online` | idle | "Internet was online at 18:30:00" |
| Same, and `offline` | idle | "Internet was offline at 18:30:00" |
| `snap.internet` is `offline` | destructive | "Internet is offline" |
| `snap.internet` is `online` and a unit has `snap.units[].online` false | warn | "Internet is online, 1 Deco is offline" ("2 Decos are offline") |
| `snap.internet` is `online` | ok | "Internet is online" |
| otherwise | idle | "Internet status not reported" |

**Summary block**

| # | Label | Data | Format and wording |
|---|---|---|---|
| 1 | Summary: Decos | `snap.units[].online`, `snap.units_reported` | "Decos 3/3 online"; "Decos not reported" |
| 2 | Summary: Clients | `snap.clients[].online`, `snap.clients_reported` | "Clients 3/4 online"; "Clients not reported" |
| 3 | Summary: updates | `snap.units[].need_upgrade` | "1 update available", "2 updates available"; omitted at 0 |
| 4 | Download | `snap.units[].down_kbps` of the unit with `snap.units[].main` true | `rateLabel`; "- -" if there is no main unit, or the value is null or negative |
| 5 | Upload | same with `snap.units[].up_kbps` | same |
| 6 | Note beside the metrics | static | "Main Deco, now"; if not live, "Main Deco, at 18:30:00" |
| 7 | Mesh map (C-08) | `snap.units[].nickname`, `snap.units[].main`, `snap.units[].mac`, `snap.units[].parent_mac`, `snap.units[].online`, `snap.units[].signal`, `snap.clients[].unit_mac` | Internet caption: "Online", "Offline", "Not reported" |
| 8 | Internet address | `snap.wan` | text, always shown in full; row hidden if the state has no data, and for an access point |

Summary items 1 and 2 keep the exact text "3/3 online" and "3/4 online".

**Online clients**: heading count is the number online. Sort by down plus up, highest first, then by name. To stop rows jumping, sort again only when the set of clients changes or the screen is opened. Show 5 rows below 1200px, 10 from 1200px. "All clients" opens Clients. Empty: "No clients are online." Not reported: "Not reported".

**Details**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | Network | `snap.network_name` | text |
| 2 | Mode | `snap.mode` | "Access point" for "AP", otherwise text as received ("Router") |
| 3 | Main Wi-Fi | `snap.ssid` | text |
| 4 | CPU / RAM | `snap.cpu`, `snap.mem` | `resourceLabel`, "16% / 50%"; caption "Main Deco" |
| 5 | Last speed test | `snap.speed_down`, `snap.speed_up`, `snap.speed_when_unix` | "Down 942 Mbps · Up 419 Mbps · Dec 19, 5:30 PM"; "No result" |

Units edge cases: no units and `snap.units_reported` true: map shows Internet only, with "No Deco units were reported." beside it. `snap.units_reported` false: map replaced by "Not reported".

## Clients

Requirements: UI-201 to UI-212.

```
960 x 640: list 340, detail 412
Clients                                 (o) Connected  Updated 18:30:00  @
------------------------------------+-------------------------------------
[ search name, IP, MAC or type    ] | Living Room iPhone
[All Decos      v][All statuses   v]| Phone · Online
Showing 4 of 4      [Sort: Name v][^]|
 v Online 3                         | Download  Upload
  [pc] Workstation     v 6.4 Mbps   | 19 Mbps   1.2 Mbps
       Wired·3rd Floor ^ 950 kbps   |
       192.168.68.20                | Connection
||[ph] Living Room...  v 19 Mbps    | Deco                    First Floor
||     6 GHz·First ..  ^ 1.2 Mbps   | Link                          6 GHz
||     192.168.68.21                | IP address     192.168.68.21 [copy]
 > Offline 1                        | MAC address  A6:11:…:55 [copy]
 > Blocked 1                        |              Private MAC
------------------------------------+-------------------------------------
```

1280 and wider: the same with list 416 and detail up to 704. Both panes scroll separately. The toolbar stays at the top of the list pane.

**Toolbar**

| Row | Control | Detail |
|---|---|---|
| 1 | Search | `aria-label` "Filter clients", placeholder "Filter by name, IP, MAC, or type…". Matches name, IP, MAC, type label, link label |
| 2 | Unit select | label "Filter by Deco unit", first option "All Decos". Shown only with 2 or more units and at least one client with a unit |
| 2 | Status select | label "Filter by status": "All statuses", "Online", "Offline". Always shown |
| 3 | Count | "Showing 3 of 4", `role="status"`, announced 500ms after typing stops. Blocked devices are not counted |
| 3 | Sort select and direction | label "Sort by": Name, Type, Connection, IP address, MAC address, Download, Upload. Default Name, ascending. Download and Upload start descending. IP sorts as numbers. Ties sort by name |

Sorting applies inside each group. Filters and sort are kept while the app runs.

**Groups** (C-18 heading with C-09 rows)

| Group | Data | Open at start | Rows |
|---|---|---|---|
| Online n | `snap.clients[].online` true | yes | ClientRow |
| Offline n | `snap.clients[].online` false | no; opens by itself when status is "Offline" or a search matches inside | ClientRow |
| Blocked n | `snap.blocked_clients[].name`, `snap.blocked_clients[].mac`, `snap.blocked_clients[].kind` | no | Name, then "type · MAC", badge "Blocked". Plain list, not selectable. Search applies, other filters hide the group |

An empty group is hidden. If `snap.blocked_clients_reported` is false, the group reads "Blocked: Not reported".

**Row data**: `snap.clients[].name`, `snap.clients[].kind`, `snap.clients[].unit_mac` (name looked up in `snap.units[].mac`), `snap.clients[].interface`, `snap.clients[].ip`, `snap.clients[].down_kbps`, `snap.clients[].up_kbps`, badges from `snap.clients[].internet_paused` and `snap.clients[].enable_priority`.

**Detail pane**

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Header | name (`<h2>`, title style) | `snap.clients[].name` | wraps; "Unknown device" if empty |
| 2 | Header | meta | `snap.clients[].kind`, `snap.clients[].online` | "Phone · Online"; type omitted if unknown |
| 3 | Metrics | Download, Upload | `snap.clients[].down_kbps`, `snap.clients[].up_kbps` | `rateLabel`, compact metric; offline "- -" |
| 4 | Connection | Deco | `snap.clients[].unit_mac` | unit name as a text button to Deco units; "Not reported" |
| 5 | Connection | Link | `snap.clients[].interface` | `connLabel` |
| 6 | Connection | IP address | `snap.clients[].ip` | text, copy |
| 7 | Connection | MAC address | `snap.clients[].mac` | text, copy; caption "Private MAC" when `isPrivateMac` |
| 8 | Access | Internet access | `snap.clients[].internet_paused` | "Paused" or "Allowed" |
| 9 | Access | Priority | `snap.clients[].enable_priority` | "On" or "Off" |

**Selection**: on first open select the first row shown (not on phones, where the list comes first). If a filter hides the selected client, keep the detail. If the client disappears from the snapshot, keep the last values and show "No longer reported by the Deco" under the name until another row is chosen.

**Empty**: `snap.clients_reported` false: "Not reported" across both panes. Reported but no clients: "No clients reported by the unit." No match: "No matching clients" with "Clear filters".

## Deco units

Requirements: UI-301 to UI-308.

```
960 x 640
Deco units                              (o) Connected  Updated 18:30:00  @
------------------------------------+-------------------------------------
||All Decos                         | First Floor
||3 units, 1 update                 | Satellite · Online
------------------------------------|
[d] 3rd Floor  [Main]  v 28 Mbps    | Download  Upload   CPU   RAM
    BE63 · 192.168.68.1 ^ 4.2 Mbps  | 12 Mbps   850 kbps 14%   50%
  [d] First Floor      v 12 Mbps    |
      BE63 · 192.168.. ^ 850 kbps   | Connection
    [d] Outside [Update available]  | Connected through         3rd Floor
        X55Pro · 192.168.68.3       | Wireless signal  2.4 GHz 3 · 5 GHz 3
------------------------------------+-------------------------------------
```

Same split as Clients. The list has one listbox: "All Decos" first (selected at start), then units in snapshot order, indented by `snap.units[].depth` (4 levels at most).

**Unit row**: `snap.units[].nickname` or fallback; `snap.units[].model` · `snap.units[].ip`; rates; badges: "Main", then "Offline" (warn) or "Update available".

**Detail for one unit**

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Header | name | `snap.units[].nickname`, `snap.units[].main` | `unitTitle` |
| 2 | Header | meta | `snap.units[].main`, `snap.units[].online` | "Main · Online", "Satellite · Offline" |
| 3 | Metrics | Download, Upload | `snap.units[].down_kbps`, `snap.units[].up_kbps` | `rateLabel`; null "—"; see "Speed of a satellite" |
| 4 | Metrics | CPU, RAM | `snap.units[].cpu`, `snap.units[].mem` | percent; null "—" |
| 5 | Connection | Connected through | `snap.units[].parent_mac` | parent's name; main unit "Internet"; unknown "Not reported" |
| 6 | Connection | Wireless signal | `snap.units[].signal` | text as received; main unit row hidden |
| 7 | Connection | Online clients | `snap.clients[].unit_mac` | count, with text button "Show clients" (opens Clients filtered to this unit) |
| 8 | Connection | IP address | `snap.units[].ip` | copy |
| 9 | Connection | MAC address | `snap.units[].mac` | copy |
| 10 | Hardware and firmware | Model | `snap.units[].model` | text |
| 11 | Hardware and firmware | Hardware | `snap.units[].hardware` | text |
| 12 | Hardware and firmware | Firmware | `snap.units[].firmware` | text |
| 13 | Hardware and firmware | Update | `snap.units[].need_upgrade`, `snap.units[].new_version` | "Update 1.3.6 …", "Update available", "Up to date"; caption "Install it from the TP-Link Deco app." when there is one |

**Speed of a satellite**: satellites sometimes report 0 while their clients are busy. Seen on 2027-01-01 with BE63 1.3.5 and X55Pro 1.7.5: all four satellites at about 14:50, and real speeds from all four half an hour later. Why is not known. If an online satellite reports no speed, the list and the detail show the sum of its online clients. The detail says "This Deco reports no speed of its own. Download and Upload are the sum of its clients.", the list says below the rows "Satellites that report no speed show the sum of their clients." The main Deco always shows its own reading.

**Detail for "All Decos"**

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Mesh | Wireless backhaul | `snap.wireless_link` | text |
| 2 | Mesh | Unit LEDs | `snap.led_schedule` | text, "On · Night mode 22:00–07:00" or "On · Night mode off", with a switch |
| 3 | Mesh | System time | `snap.timezone` | text |
| 4 | Maintenance | Auto-update | `snap.auto_update` | text |
| 5 | Maintenance | Scheduled reboot | `snap.reboot_schedule` | text |
| 6 | Firmware | one row per entry | `snap.firmware_list[].model`, `snap.firmware_list[].hardware` as label; `snap.firmware_list[].current_version`, `snap.firmware_list[].need_upgrade`, `snap.firmware_list[].new_version` as value | "BE63 · 1.0": "1.3.4 …", then "Update …", "Update available" or "Up to date"; version missing "—"; model missing "Deco" |

**Unit LEDs** is a SwitchRow (C-23) for night mode, named "Night mode of the unit LEDs".

**Empty**: `snap.units_reported` false: "Not reported" in the list, "All Decos" still works. Reported and none: "No Deco units are connected to this network." `snap.firmware_reported` false or an empty list: "Not reported". The app never sends the read for this list (WCT-170), so with a real Deco it is always "Not reported".

## Wi-Fi

Requirements: UI-401 to UI-404. One column, 704 maximum, same at all sizes.

```
Networks
Main                                                             HomeMesh
Guest                                                Off · HomeMesh_Guest
IoT                                                    Off · HomeMesh_IoT
MLO                                       Off · HomeMesh_MLO · 5 GHz, 6 GHz
Bands
2.4 GHz                                     HomeMesh · ch 6 · 40 MHz
5 GHz                                       HomeMesh · ch 48 · 160 MHz
6 GHz                                       HomeMesh 6GHz · ch 85 · 320 MHz
Radio behaviour
Fast Roaming (802.11r)                                                 On
```

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Networks | Main | `snap.ssid` | text |
| 2 | Networks | Guest | `snap.guest` | text as received |
| 3 | Networks | IoT | `snap.iot` | text as received |
| 4 | Networks | MLO | `snap.mlo` | text as received |
| 5 | Bands | `snap.wifi_bands[].label` | `snap.wifi_bands[].ssid`, `snap.wifi_bands[].channel`, `snap.wifi_bands[].width`, `snap.wifi_bands[].enabled`, `snap.wifi_bands[].guest_on`, `snap.wifi_bands[].guest_ssid` | "ssid · ch N · width", then "Off" if `enabled` is false, then "Guest name" or "Guest on" if `guest_on` is true |
| 6 | Radio behaviour | Fast Roaming (802.11r) | `snap.fast_roaming` | text, with a switch |
| 7 | Radio behaviour | Beamforming | `snap.beamforming` | text, with a switch |
| 8 | Radio behaviour | Client Isolation | `snap.client_isolation` | text, with a switch; not for an access point |

No bands: one row "Bands", "Not reported". There is no password row and no text about one.

The three radio rows are SwitchRows (C-23). Fast Roaming and Beamforming ask first: "Turn off Beamforming?", "Wi-Fi drops for a short time for every wireless device, also for this one if it uses Wi-Fi. They connect again by themselves."

## Internet

Requirements: UI-501 to UI-504. One column, 704 maximum.

```
Connection
Status                                                           (o) Online
WAN                                            Dynamic IP · 203.0.113.42
Gateway                                                   203.0.113.1
DNS                                                   1.1.1.1 · 9.9.9.9
IPv6                                  On · dynamic_ip · 2001:db8::1
Secure DNS (DoH)                                        On · Cloudflare
WAN port and address
...
Last speed test                                        Dec 19, 5:30 PM
Download    Upload      Latency   Score
942 Mbps    419 Mbps    12 ms     60 of 60
Traffic and backup
...
```

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Connection | Status | `snap.internet` | dot plus "Online", "Offline" or "Not reported" |
| 2 | Connection | WAN | `snap.wan` | text, CopyButton |
| 3 | Connection | Gateway | `snap.gateway` | text, CopyButton |
| 4 | Connection | DNS | `snap.dns` | text |
| 5 | Connection | IPv6 | `snap.ipv6` | text, CopyButton |
| 6 | Connection | Secure DNS (DoH) | `snap.doh` | text |
| 7 | WAN port and address | Fixed WAN Port | `snap.fixed_wan_port` | text |
| 8 | WAN port and address | MAC Clone | `snap.mac_clone` | text |
| 9 | WAN port and address | IPTV / VLAN | `snap.iptv_vlan` | text |
| 10 | WAN port and address | DDNS | `snap.ddns` | text |
| 11 | Last speed test | time, right of the heading | `snap.speed_when_unix` | `formatTimestamp`; omitted if null |
| 12 | Last speed test | Download, Upload | `snap.speed_down`, `snap.speed_up` | `rateLabel`, "942 Mbps"; 0 is "--"; null is "—", read as "Not reported" |
| 13 | Last speed test | Latency | `snap.speed_ping` | "12 ms", rounded; omitted if null or 0 |
| 14 | Last speed test | Score | `snap.speed_score` | "60 of 60"; omitted if null |
| 15 | Last speed test | Result band, caption under the metrics | `snap.speedtest_label` | "Download result: ≥ 50 Mbps" |
| 16 | Traffic and backup | QoS bandwidth setting | `snap.qos_down`, `snap.qos_up` | "Down 2.6 Gbps · Up 1.3 Gbps" (`qosLabel` without its prefix); "Not reported" |
| 17 | Traffic and backup | DPI / AI-QoS | `snap.dpi_qos` | text |
| 18 | Traffic and backup | Internet Backup | `snap.internet_backup` | text |
| 19 | Traffic and backup | VPN Client | `snap.vpn_client` | text |

WAN, gateway and IPv6 are always shown in full, each with a CopyButton when an address is present. No speed test yet (label "no result"): "No result", caption "Run a speed test in the TP-Link Deco app." No answer from the Deco (`snap.speed_down` and `snap.speed_up` null and the label empty): "Not reported". There is no start button.

## Local network

Requirements: UI-601 to UI-604. Rows 704 maximum, tables 960 maximum.

```
Router
LAN IP                                       192.168.68.1 · 255.255.252.0
DHCP Pool        192.168.68.50 – 192.168.71.250 · GW 192.168.68.1
UPnP                                                                   On
SIP ALG                                                                On
DHCP leases 3
Name                 IP               MAC                  Lease
Workstation          192.168.68.20    20-43-A8-C7-62-2B    1 h 58 min
```

| # | Section | Label or columns | Data | Format |
|---|---|---|---|---|
| 1 | Router | LAN IP | `snap.lan_config`, else `snap.lan` | text |
| 2 | Router | DHCP Pool | `snap.dhcp_pool` | text |
| 3 | Router | UPnP | `snap.upnp` | text, with a switch |
| 4 | Router | SIP ALG | `snap.sip_alg` | text, with a switch |
| 5 | DHCP leases n | Name, IP, MAC, Lease | `snap.dhcp_leases[].name`, `snap.dhcp_leases[].ip`, `snap.dhcp_leases[].mac`, `snap.dhcp_leases[].lease_time` | table |
| 6 | DHCP reservations n | Name, IP, MAC | `snap.reservations[].name`, `snap.reservations[].ip`, `snap.reservations[].mac` | table |
| 7 | Port forwarding n | Service, Protocol, External, Internal, Status | `snap.port_forwarding[].name`, `snap.port_forwarding[].protocol`, `snap.port_forwarding[].external_port`, `snap.port_forwarding[].internal_ip`, `snap.port_forwarding[].internal_port`, `snap.port_forwarding[].enabled` | Internal is "ip:port"; status "Enabled", "Disabled", null "—", plain text |
| 8 | Static routes n | Name, Network, Gateway, Interface, Status | `snap.static_routes[].name`, `snap.static_routes[].network`, `snap.static_routes[].mask`, `snap.static_routes[].gateway`, `snap.static_routes[].interface`, `snap.static_routes[].enabled` | Network is "net / mask" |

| Table | Flag for "Not reported" | Empty sentence |
|---|---|---|
| DHCP leases | `snap.dhcp_leases_reported` | "No active DHCP leases" |
| DHCP reservations | `snap.reservations_reported` | "No address reservations" |
| Port forwarding | `snap.port_forwarding_reported` | "No port forwarding rules" |
| Static routes | `snap.static_routes_reported` | "No static routes" |

An empty or unreported table shows one text line, not an empty header.

## Security

Requirements: UI-701 to UI-703. One column, 704 maximum.

```
Protection
HomeShield                                                      Web · IoT
Network Quality          Channels optimal · 3 alerts (upnp, wps, firmware ver)
Family
Parental controls                                                    Kids
Kids                                                               Active
  2 devices · Filter: teen · Time limits, Bedtime
Access control
...
```

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Protection | HomeShield | `snap.homeshield` | text |
| 2 | Protection | Network Quality | `snap.network_quality` | text |
| 3 | Family | Parental controls | `snap.parental` | text |
| 4 | Family | Family Time | `snap.family_time` | text |
| 5 | Family | Family Care | `snap.family_care` | text |
| 6 | Parental profiles n | `snap.parental_profiles[].name` ("Unnamed profile") | `snap.parental_profiles[].internet_blocked` | "Paused" or "Active" as text |
| | | caption under the name | `snap.parental_profiles[].client_count`, `snap.parental_profiles[].filter_level`, `snap.parental_profiles[].time_limits_enabled`, `snap.parental_profiles[].bed_time_enabled`, `snap.parental_profiles[].off_time_enabled` | "2 devices · Filter: teen · Time limits, Bedtime, Off time"; parts omitted when absent |
| 7 | Access control | Access Control | `snap.access_control` | text |
| 8 | Access control list n | `snap.access_control_list[].name` | `snap.access_control_list[].kind`, `snap.access_control_list[].mac` | caption "type · MAC", badge "Listed" |
| 9 | Blocked clients n | `snap.blocked_clients[].name` | `snap.blocked_clients[].kind`, `snap.blocked_clients[].mac` | caption "type · MAC", badge "Blocked" |

| List | Flag | Empty sentence |
|---|---|---|
| Parental profiles | `snap.parental_reported` | "No parental control profiles" |
| Access control list | `snap.access_control_list_reported` | "No access control entries" |
| Blocked clients | `snap.blocked_clients_reported` | "No blocked clients" |

## Messages

Requirements: UI-801, UI-802. One column, 704 maximum.

```
Firmware update available   [Unread]                      Dec 19, 5:30 PM
A new version is ready for First Floor.
--------------------------------------------------------------------------
New device joined                                         Dec 18, 9:02 AM
Studio Tablet joined the network
```

| # | Part | Data | Format |
|---|---|---|---|
| 1 | Title, body 500 (600 if unread) | `snap.messages[].title` | See below |
| 2 | Badge | `snap.messages[].read` false | "Unread" |
| 3 | Time, caption, right | `snap.messages[].time_unix` | `formatTimestamp`; omitted if 0 |
| 4 | Detail, small, wraps | `snap.messages[].detail` | text; omitted if empty |
| 5 | Note under the list | static | "Read-only. Approving requests stays in the Deco mobile app. Its reward-time choices are 0.5 h, 1 h, 2 h, and Unlimited, with 30 minutes preselected." |

Title: `new_client` becomes "New device joined", `firmware_upgrade` becomes "Firmware update available". Any other value made only of lower-case letters, digits and underscores gets spaces for underscores and a capital first letter. Anything else is shown as received. Empty: "Message".

Order as received. Rows are an `<ul>`, not clickable; reading here does not mark anything as read on the Deco.

**Empty**: `snap.messages_reported` false: "Not reported". This is what a real Deco shows for now: the app does not send the read, because it may mark the messages as read (WCT-162). Text: "Deco does not ask for messages, because reading them might mark them as read." List empty and `snap.message_count` above 0: "3 messages" with caption "The Deco reported a count but no text." List empty and count 0: "No messages".

## Connection

Requirements: UI-901 to UI-912. In a browser, [07](07-web.md#where-the-login-is-kept) changes three texts. One column, form 416 wide, rows 704 maximum.

```
Signed out                              Connected
Connect to your Deco                    Connected to 192.168.68.1
Deco address                            Account            user@example.com
[ Select or type an address      v]     Updated                    18:30:00
Account email                           [Disconnect] [Forget saved login]
[                                ]
Account password                        Refresh
[                          (eye) ]      Auto-refresh   (On, every 30 s | Off)
Used only to sign in. Stored in this    
device's secure storage.                > TMP call log        4 calls
[ Connect ]
```

**Form** (signed out, connecting, failed)

| # | Field | Data | Behaviour |
|---|---|---|---|
| 1 | Deco address | `login.host` as start value; `found[].ip`, `found[].model` | C-19, placeholder "Select or type an address", `autocomplete="off"` |
| 2 | Account email | `login.email` as start value | `type="email"`, `autocomplete="username"`. Do not block unusual addresses; check only that it is not empty |
| 3 | Account password | never prefilled, never returned by the backend | `type="password"`, `autocomplete="off"`; button "Show password" / "Hide password" acts only on what the user typed. Cleared from state right after Connect is sent |
| 4 | Help text | static | With a saved login for this address and email: "Saved on this device. Leave the password blank to use it." Otherwise: "Used only to sign in. Stored in this device's secure storage." If the store is missing or locked: "This device cannot save the password. You will need it again next time." |
| 5 | Connect | command `connect` | Primary. Enter submits. While connecting: "Connecting…", fields read-only |
| 6 | Forget saved login | command `forget_login` | Outline. Only when `login.host` exists. Opens C-21 |

Validation on submit, shown under the field and linked with `aria-describedby`, focus on the first error: "Enter the Deco address.", "Enter the account email.", "Enter the account password." The last one does not apply when the saved login matches. Errors from the backend (`snap.error`) appear in the banner, not under a field, and the typed address and email stay.

**Connected**

| # | Section | Label | Data | Format |
|---|---|---|---|---|
| 1 | Session | Deco address | `snap.host` | copy |
| 2 | Session | Account | `login.email` | text; "Not saved" if there is no saved login |
| 3 | Session | Last update | `snap.pulled_at_unix` | `formatClockTime` |
| 4 | Session | Disconnect, Forget saved login | commands `disconnect`, `forget_login` | Outline buttons. Disconnect needs no confirmation; it clears the data and keeps the login |
| 5 | Refresh | Auto-refresh | local | C-02 with text: "On (30 s)", "Off". Caption: "Runs only while Deco is on screen." |
| 6 | Diagnostics | TMP call log | `snap.log[].when`, `snap.log[].endpoint`, `snap.log[].note`, `snap.log[].ok` | C-18, closed at start |
| 7 | Diagnostics | Partial read | `snap.sync_summary` | in the banner |

The Refresh and Diagnostics sections are visible in every state. The refresh button in the page bar is the "Refresh data now" action.

**Call log**: the note of a read holds its size, its whole time and where that time went, in milliseconds: "123161 bytes · 8600 ms (pause 100, answer 2500, 15 more parts 6000)". Pause is the app's own waiting, answer is the time to the first part, and "asked twice" follows a refusal. Summary "No calls yet", "1 call", "4 calls", or "3 ok · 1 failed". Open: newest first, monospace 12/16, columns time, endpoint, note, result ("ok" muted, "error" in `--destructive` with an icon). A long endpoint breaks after an underscore, never inside a word. Maximum height 320, scrolls inside, focusable region. A "Copy log" button copies those four fields. Empty: "No TMP calls recorded yet."

**Special states**

| State | Content above the form or session rows | Actions |
|---|---|---|
| Locked | Form with address and email kept, focus in the password field, text: "Enter the password again. Nothing is sent until you press Connect." The saved password must not be reused, and blank is not accepted | "Connect" |
| Paused | "Paused. The TP-Link Deco app can sign in now." | "Resume" (primary), "Disconnect" |
| Waiting | "The TP-Link Deco app is using the Deco. Trying again in 0:42." from `snap.connection.retry_at_unix` | "Pause". No button for an earlier try: the session refuses it (SES-025) |
| Identity changed | Rows "Known fingerprint" `snap.connection.old_fingerprint` and "New fingerprint" `snap.connection.new_fingerprint`, monospace, wrapped, with copy. Text: "This happens after a factory reset or a replacement. It can also mean that another device is answering at this address. No password was sent." | "Stay disconnected" (first), "Trust this Deco" (outline, opens C-21) |
| Not reachable | "Can't reach your Deco at 192.168.68.1." (the banner above gives the advice). The form keeps its values. This is never counted as a refused password | "Try again" |
| Unsupported | "This Deco accepts only a TLS connection, which this app cannot use yet." | "Try another address" (clears the address and focuses it) |

"Pause" also appears in the page bar, left of Refresh, as an outline button named "Pause and let the TP-Link Deco app connect", while Connected. Not on phones: there it stays in the session rows.

## About

Requirement: UI-951. One column. Works in every state.

| # | Label | Value (static unless noted) |
|---|---|---|
| 1 | Version | `version` of `package.json`, put in when the app is built |
| 2 | Data source | "TMP channel over SSH" |
| 3 | Writes | the names of all switches: "Night mode of the unit LEDs, Fast Roaming, Beamforming, Client Isolation, UPnP, SIP ALG"; an access point leaves out the last three |
| 4 | Refresh | "On connect, every 30 s, the client list every 2 min (auto-refresh on), and on Refresh data now" or "On connect and on Refresh data now (auto-refresh off)" (local setting) |

Below: "Deco shows information from your router. It changes only the settings listed under Writes, and only when you use their switch."

## Needs new data

Ideas from the reference, or natural next steps, that the snapshot cannot support. **Do not build these and do not show placeholders.**

| Idea | Missing |
|---|---|
| Signal bars or dBm per client | No signal field in `UiClient` |
| "Ethernet" or "Wireless" on map lines | No link type per unit. `snap.units[].signal` gives levels only |
| Signal in dBm per unit | Only levels 0 to 3 or so are parsed |
| Time connected per client | No timestamp or duration |
| Usage charts, monthly report | No history. The app keeps only the last snapshot |
| Data used per client | Only current rates |
| Wi-Fi security mode, hidden network flag | Not in `UiWifiBand` |
| Preferred Deco or band per client, mesh setting per client | Not in `UiClient` |
| WPS state | Only mentioned inside the `snap.network_quality` text |
| Internet uptime, outage history | Not read |
| Firmware release notes | Only the version is read |
| Separate WAN type and WAN address | Joined in the `snap.wan` string. Separate fields would remove the need to search the text for addresses |
| Signal levels as numbers | Joined in the `snap.units[].signal` string. Same reason |
