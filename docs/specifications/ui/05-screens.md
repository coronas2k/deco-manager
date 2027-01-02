# 05. Screens

Component IDs (C-##) refer to [04](04-components.md). Requirement IDs (UI-###) refer to [06](06-accessibility-and-testing.md). Field tables are in display order. All pages can be seen in [mockup.html](mockup.html), with made-up data; the [README](README.md#the-mock-app-and-this-text) lists where this text wins over it.

Rules for every page:

- "Row" means ValueRow (C-05). A single string value is shown exactly as received; empty becomes "Not reported".
- The connection state comes from `connectionView` in [03](03-layout-and-navigation.md#state-function). [03](03-layout-and-navigation.md#which-page-a-state-shows) says which page each state shows.
- The router's own words stay in the code and the protocol. On screen: **device** for a client, **Deco** for a unit.

**Not live.** While old data is on screen, its numbers, lines and bars stay, because the strip gives their time. Numbers turn `--muted-foreground`, teal lines and bars turn `--flow-past`, sentences are in the past tense, and what can be changed shows its value without a control.

## Router or access point

Requirements: UI-120 to UI-122.

A Deco works as the router of the home, or as an access point behind another router (`snap.mode`). As an access point it gives out no addresses and filters nothing, but it still answers the questions about that, with "Off", nothing, or values from its time as a router. Those values are wrong for the home, so the app does not show them. `isAccessPoint` in `src/lib/mode.ts` decides everywhere; it knows "AP" and everything with "access" in it. **Any other mode, also an empty one, shows everything.**

| Where | Left out as an access point | Stays, or is added |
|---|---|---|
| Network | | A node "Router" between Internet and the main Deco. Under the headline: "The Decos work as access points." |
| Settings, Wi-Fi | | everything |
| Settings, Internet | Address, IPv6, DNS over HTTPS, MAC clone, IPTV / VLAN, DDNS, QoS bandwidth, DPI / AI-QoS, Internet backup, VPN client | The section is called "WAN port": Status, Fixed WAN port, Last speed test; Gateway and DNS only if the Deco reports them |
| Settings, Local network | Router address, Address range, UPnP, SIP helper, all four lists | The section is called "Access point": Network, Mode, and "Deco address", the IP of the main Deco |
| Settings, Security | Client isolation, HomeShield, Parental controls, Family Time, Family Care, Parental profiles | Network quality, Access control, both lists |
| About Deco | the changes it does not have | |

Settings then has one more section, "Done by your router", with the text "This Deco works as an access point, so these are set in the router it is connected to." and a row for each of Internet, Local network and Security that names what was left out. So nothing disappears without a word. A row with a switch stays while a change of it waits for the user, because only that row can clear it.

Sources, read on 2027-01-01:

- TP-Link's table of both modes, [FAQ 2399](https://www.tp-link.com/us/support/faq/2399/): only as a router: HomeShield, parental control, QoS, IPv4, IPv6, LAN IP, DHCP server, MAC clone, IPTV/VLAN, address reservation, port forwarding, DDNS, SIP ALG, UPnP, VPN, static routing, device isolation. In both modes: speed test, network optimization, block list, fast roaming, beamforming, LED control, IoT network, reboot schedule.
- [FAQ 1842](https://www.tp-link.com/us/support/faq/1842/): as an access point, the main router gives out the addresses.
- [Deco App Guide, firmware 1.12](https://static.tp-link.com/upload/manual/2025/202501/20250108/1910013892_Deco%20App%20User%20Guide_FW1.12.0.pdf): "NAT, Parental Controls, QoS, Device Isolation, and Connection Alerts are not supported in this mode".
- Our own conclusion, because no page names them: Secure DNS and Internet Backup belong to the router, and Fixed WAN Port and Access Control stay.

## Network

Requirements: UI-101 to UI-119.

```
(o) Everything is online                                    Download   Upload
    4 Decos, 19 of 21 devices                               88 Mbps    12 Mbps

                     +--------------- 52 Mbps ---------------+
[globe]--88 Mbps--[deco]----3.4 Mbps----[deco]               [deco]--21 Mbps--[deco]
Internet          Main Hall             Kitchen              Study            Loft
Online            Main Deco             Good link            Strong link      Good link, update ready
                   |- Living room TV     |- Kitchen display   |- Studio tablet |- Loft TV
                   |  25 Mbps            |  3.1 Mbps          |  19 Mbps       |  12 Mbps
                   |  =========------    |  =-----------      |  =======----   |  ====-------
                   |- 2 idle             |- 1 idle, 1 offline |- 2 idle        |- 2 idle, 1 offline

Highlight  [Wired 3] [6 GHz 2] [5 GHz 6] [2.4 GHz 8]
```

**Headline** (`<h1>`, heading style, dot 9px). First match wins. `{Deco}` is the name of the Deco.

| Condition | Dot | Headline |
|---|---|---|
| Not live, `snap.internet` is `online` or `offline` | idle | "Internet was online at 18:30:00", "Internet was offline at 18:30:00" |
| `snap.internet` is `offline` | destructive | "The internet is down" |
| `snap.internet` is neither | idle | "Internet status not reported" |
| `snap.units_reported` is false | ok | "The internet is online" |
| one Deco has `snap.units[].online` false | warn | "{Deco} is offline" |
| more than one | warn | "2 Decos are offline" |
| otherwise | ok | "Everything is online" |

**Sentence below**, muted. Not live comes before all others, because they speak of now.

| Condition | Text |
|---|---|
| The internet is down | "The Decos work, but {main Deco} has no connection to the internet." If a Deco is offline too: "{main Deco} has no connection to the internet, and 1 Deco is offline." |
| A Deco is offline | "The internet works. The devices on {Deco} have no connection." For more than one: "The internet works. The devices on these Decos have no connection." |
| Not live | "4 Decos and 19 of 21 devices were online." |
| otherwise | "4 Decos, 19 of 21 devices", then ". The Decos work as access points." for an access point |

The first number counts Decos that are online, the second online devices out of all in `snap.clients`. "1 Deco". If `snap.units_reported` is false: "Decos not reported"; if `snap.clients_reported` is false: "Devices not reported".

**Download and Upload**: `snap.units[].down_kbps` and `up_kbps` of the unit with `main` true, `rateLabel`, so 0 is "0 kbps"; "- -" when there is no main Deco or the value is null or negative. The `title` and the accessible description say "Reading of the main Deco". The labels are the same for an access point (the owner's decision, 2027-01-01). There it may not be the speed of the whole home: on 2027-01-01 a satellite was faster in three of four samples, and in the fourth the main Deco showed the traffic of a satellite's device before that satellite did. The Decos seem to measure at different moments; whether the main Deco counts everything is not known. Do not add the Decos up either, because traffic that passes two of them could count twice.

**The flow** is C-08, as Columns or as Tree ([03](03-layout-and-navigation.md#columns-or-tree)). Both show the same things in the same order:

| Part | Data | Text |
|---|---|---|
| Internet | `snap.internet` | "Online", "No connection", "Not reported"; not live "Was online", "Was offline". Opens Settings at Internet |
| Router, only for an access point | `snap.mode` | "Router", nothing else. Opens Settings at "Done by your router" |
| Each Deco | `snap.units[]`, joined by `parent_mac` | Name (`nickname`, else "Deco"), then the caption of C-08. Opens its panel |
| Connector to a Deco | the speed of the Deco at its far end, as below | `rateLabel`; no text while it is offline or not reported |
| Each device | `snap.clients[]`, joined by `unit_mac` | C-09. Opens its panel |
| The other devices of a Deco | count | "18 more active, 2 idle, 1 offline"; pressing it shows them in place, "Show less" hides them |
| Devices without a Deco | `snap.clients[].unit_mac` empty or unknown | A group at the end, below the columns: "Deco not reported", with the same rows |

- **Speed of a Deco**: its own reading. Satellites sometimes report 0 while their devices are busy. Seen on 2027-01-01 with BE63 1.3.5 and X55Pro 1.7.5: all four satellites at about 14:50, and real speeds from all four half an hour later. Why is not known. An online satellite without a speed of its own therefore shows the sum of its online devices, and its panel says so. The main Deco always shows its own reading.
- **The numbers need not add up.** Decos and devices come from different reads. Show each as it was read; do not correct one from the other.
- **Busy, idle, offline**: a device is busy when its download or upload is above 0. Busy ones come first, by download, then upload, then name. Idle and then offline ones follow by name.
- **Eight per Deco.** Each Deco shows its 8 busiest devices. All others stand behind the count, so that one Deco with many devices does not push the rest off the page. The limit is the same in Columns and in Tree, on every screen size. All devices at once are on [Devices](#devices).
- **Rows do not jump.** Sort and group when the page opens, when the set of online devices changes, and after a press on Refresh. In between, rows only change their numbers: a device that falls silent stays in place and reads "Idle", and one that starts joins the end of the busy rows, or the count if 8 are shown already. The numbers in the count are always the present ones.
- **The count is open at first** only in Columns, with a window at least 800px high and at most 8 devices on every Deco. What the user opened or closed is kept while the app runs.

**Highlight** (C-26) stands below the flow.

**Edge cases**

| Case | Shows |
|---|---|
| `snap.units_reported` false | Internet, then "Decos not reported", then all devices as "Deco not reported" |
| Reported, but no Decos | Internet, then "No Decos were reported." |
| `snap.clients_reported` false | The Decos without devices, and below them "Devices not reported" |
| A Deco without devices | "No devices" in place of the rows |
| A Deco is offline | Its devices count as offline on every page, also if the older list of devices still calls them online; they stand behind the count |

## Devices

Requirements: UI-230 to UI-244. The same devices as in the flow, in one table (C-17), to compare them, to narrow them down and to look one up.

```
Devices
19 of 21 online                                            [Deco v] [Type v] [Link v] [Status v]

Name ^                  Deco        Link      IP address       MAC address         Download     Upload
[lamp] Desk lamp        Study       2.4 GHz   192.168.68.92    AA-BB-CC-DD-EE-1E       Idle          -
[cam]  Doorbell         Main Hall   2.4 GHz   192.168.68.59    AA-BB-CC-DD-EE-13   120 kbps   1.4 Mbps
```

| # | Column | Data | Format | Sorts |
|---|---|---|---|---|
| 1 | Name | `snap.clients[].name`, icon from `kind` | "Unknown device" if empty | by text, numbers in names as numbers |
| 2 | Deco | `unit_mac` | name of the Deco; "Not reported" | by text |
| 3 | Link | `interface` | `connLabel`; "Not reported", as for offline devices: the router then gives only the name of their network (`main`, `guest`, `iot`), and that is not a link | Wired, MLO, 6 GHz, 5 GHz, 2.4 GHz |
| 4 | IP address | `ip` | "Not reported" if empty | as a number |
| 5 | MAC address | `mac` | | by text |
| 6 | Download | `down_kbps` | as in C-09: the rate, "Idle", "Paused", "Offline" or "- -" | highest first |
| 7 | Upload | `up_kbps` | the rate; "—" where Download has a word | highest first |

- **Line under the title**: "19 of 21 online"; not live "19 of 21 were online". With a filter in use "3 of 21 devices" and the text button "Clear filters".
- **Order**: by name at first, because the flow already puts the busiest first. A press on a header sorts by it, a second press turns the order round. Offline devices always come last, and values that were not reported come last among the online and among the offline ones. Equal values sort by name.
- **Offline devices** stand behind a count after the online ones, a row "201 offline" (C-17), because a Deco remembers devices for a long time: at home, 201 of 257 were offline. Pressing it shows them below the count, in the order of the table. Closed at first; the choice is kept while the app runs. There is no count, and they are shown at once, if no online device is left or "Offline" is chosen in Status. The numbers under the title include them.
- The order is kept while the app runs. Rows do not jump: the rule of the flow applies here too.
- **Phones**: the pill "Sort" (C-28) beside the title offers Name, Deco, Link, IP address, Download and Upload, each in its first direction. MAC address is there only if the table is sorted by it already. The filters stand in a line below the title. A row shows the download, or the upload while sorting by it.
- A row opens the panel of the device. Blocked devices are not in this table; they are in Settings, Security.
- There is no search field here, because Find does that.
- **Empty**: "Devices not reported", or "No devices were reported.", in place of the table and without the filters.

**Filters** (C-28), at the right of the title, above the table:

| # | Filter | Choices | Data |
|---|---|---|---|
| 1 | Deco | every Deco, in the order of the flow | `unit_mac` |
| 2 | Type | the types that occur, by text | `kindLabel(kind)` |
| 3 | Link | the links that occur, in the order of the column | `connLabel(interface)` |
| 4 | Status | Active, Idle, Offline | `online`; Active means busy, as in [the flow](#network) |

- Several choices in one filter add up: Kitchen or Study. The filters together narrow down: Kitchen or Study, and only phones. Nothing chosen means all.
- Deco, Type and Link also offer "Not reported", last, if a device lacks that value. So every device can be found with each filter.
- **Counts**: each choice shows how many devices it would give together with the other filters. A choice with 0 stays and can be pressed.
- **Nothing left**: "No device matches these filters." in place of the table, in the middle, muted. The filters stay.
- "Clear filters", under 360px "Clear", empties all four and puts the focus on the title, because the button is gone then.
- Filters stay through a refresh, with every other page and while the data is not live. They are not stored: Disconnect, "Forget saved login" and the end of the app clear them. A chosen value stays in its menu even if no device has it any more, so that it can be taken back.
- After a refresh the table follows the filters: a device that falls silent leaves "Active".
- A filter changes only this table, never the flow, the counts on Network or what Find finds.

## Panels

Requirements: UI-201 to UI-212, UI-303 to UI-308. C-24 is the frame.

**Device**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | name (`<h2>`) | `snap.clients[].name` | wraps; "Unknown device" if empty |
| 2 | below the name | `snap.clients[].kind`, `online` | "TV, online"; the type is left out if unknown; not live "TV, online at 18:30:00" |
| 3 | Download, Upload | `down_kbps`, `up_kbps` | `rateLabel`, so 0 is "0 kbps"; "- -" below 0 and for an offline device |
| 4 | Path | `unit_mac`, `snap.units[].parent_mac` | "Internet → Main Hall → Study"; with "Router" after Internet for an access point; "Not reported" |
| 5 | Link | `interface` | `connLabel` |
| 6 | IP address | `ip` | copy |
| 7 | MAC address | `mac` | copy; caption "Private MAC" when `isPrivateMac` |
| 8 | Internet access | `internet_paused` | "Paused" or "Allowed" |
| 9 | Name | `state.clients[]` | form (C-29) with one field. 1 to 64 bytes. Not while it has priority |
| 10 | Mesh steering | `state.clients[].mesh` | switch, caption "Lets the Decos move this device to a better one". No row while the device is offline |
| 11 | Fixed Deco and band | `state.clients[].pinned` | switch. On ties the device to the Deco and the band that it uses now, and asks for the word PIN. Off asks first, without a word |
| 12 | High priority | `state.clients[].priority`, `enable_priority` | switch, caption "For one hour". Needs QoS with its rates. Where it cannot be changed: "Priority", "On" or "Off" |
| 13 | Client isolation | `state.clients[].isolated` | switch. On asks first. Only while the isolation of the whole network is on, and only as a router |
| 14 | Access to the network | `state.clients[].block_refusal`, `snap.blocked_clients` | the button "Block", which asks first. "Blocked", with the way back to Settings, Blocked devices. "Allowed", with the reason, for a device that has to stay: this one, the computer of the app, a Deco, the router |

Rows from 10 on come from the command `setting_state` and are there only while the data is live. A row that cannot be changed says why.

If the device leaves the snapshot, keep its last values and show "No longer reported by the Deco" under the name until the panel closes.

**Deco**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | name (`<h2>`) | `snap.units[].nickname` | "Deco" if empty |
| 2 | below the name | `main`, `online` | "Main Deco, online", "Satellite, offline" |
| 3 | Download, Upload | `down_kbps`, `up_kbps` | as above; for a sum, the caption "This Deco reports no speed of its own. This is the sum of its devices." |
| 4 | Connected through | `parent_mac` | parent's name as a button that opens its panel; not for the main Deco; "Not reported" |
| 5 | one row per band, "5 GHz signal" | `signal` | "3 of 3", "2 of 3"; a level above 3 is shown alone; not for the main Deco |
| 6 | CPU, RAM | `cpu`, `mem` | percent; for a satellite only if reported; for the main Deco "Not reported" |
| 7 | Model, Hardware, Firmware | `model`, `hardware`, `firmware` | text |
| 8 | Update | `need_upgrade`, `new_version` | "1.3.6 is ready" or "An update is ready" in `--warn`, caption "Install it from the TP-Link Deco app."; left out when there is none |
| 9 | IP address, MAC address | `ip`, `mac` | copy |
| 10 | Devices online | `snap.clients[].unit_mac` | count; "Not reported" |
| 11 | Location | `state.units[]` | pill (C-28) with the ten places of WCT-120, sent at once. A Deco with a name of the user's own shows that name and "Only the TP-Link Deco app can put that back". Only live |

**Connection**: see [below](#connection).

## Find anything

Requirements: UI-220 to UI-224. C-25.

Finds in the last reading, not on the router. Without a word it offers four entries: DNS, Address, the 5 GHz channel, Firmware.

| Kind | Found by | Shows | Opens |
|---|---|---|---|
| Device | name, IP, MAC, type, link, name of its Deco | rate or "Offline", and IP | Network, with its panel |
| Deco | name, model, IP, MAC | model and IP | Network, with its panel |
| Setting | its label and its value | the value | Settings, at that row |
| List entry | its name and address | the name of its list | that list |

Hits in a name come first, then the others; inside both, devices, Decos, settings, lists. At most 7 rows, then "and 12 more, keep typing". Nothing found: "Nothing in the last reading matches." A device that is found behind a closed count opens that group too.

## Settings

Requirements: UI-401 to UI-409, UI-501 to UI-504, UI-601 to UI-603, UI-701 to UI-703.

One page with its sections below each other, and the list of them at the left (C-27): Wi-Fi, Internet, Local network, Security, Decos, This app, [Log](#log). An access point has the names of the table [above](#router-or-access-point), and "Done by your router" before "This app". Not live, one line stands under the title: "Resume to change a setting." while paused, "Refresh to change a setting." when out of date, otherwise "Settings can be changed again when Deco is connected."

Rows with a switch are C-23. Rows marked *list* show the count and, if it is not 0, open a page with the entries.

**Wi-Fi**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | one row per band, `snap.wifi_bands[].label` | `channel`, `width`, `enabled`, `ssid`, `guest_on`, `guest_ssid` | "Channel 48, 160 MHz"; then the name of the network if it is not the one in row 2; "Off"; "Guest {name}" or "Guest on". No bands: one row "Bands", "Not reported" |
| 2 | Name | `snap.ssid` | text |
| 3 | Guest network | `snap.guest`, `state.guest` | as received, with a switch. Then, as far as the Deco tells them: "Guest time limit" (pill: 1 hour, 4 hours, 1 day, No limit), "Guest isolation" (switch), "Guest speed limit" (form, 1 to 1000 Mbps). The last two only while the guest network is off. All of them ask first, because Wi-Fi drops for 10 to 30 seconds |
| 4 | IoT network | `snap.iot` | as received |
| 5 | Multi-link (MLO) | `snap.mlo`, `state.mlo` | as received, with a switch. While it is on and the Deco offers more than two bands, "Multi-link bands" (pill) with every choice of two or more. Both ask first |
| 6 | Fast roaming | `snap.fast_roaming` | switch, asks first |
| 7 | Beamforming | `snap.beamforming` | switch, asks first |
| 8 | ECO mode | `snap.eco_mode` | "Off", "On · All day", "On · 23:00–06:00". No row when it is empty: many Decos do not have it. The switch asks for the word ECO. On means all day; hours can only be set in the TP-Link Deco app |

There is no password row and no text about one.

**Internet**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | Status | `snap.internet` | "Online", "Offline", "Not reported" |
| 2 | Address | `snap.wan` | as received, in full, copy |
| 3 | Gateway | `snap.gateway` | copy |
| 4 | DNS | `snap.dns` | text |
| 5 | IPv6 | `snap.ipv6` | in full, copy |
| 6 | DNS over HTTPS | `snap.doh` | text |
| 7 | Last speed test | `snap.speed_down`, `speed_up`, `speed_ping`; caption `speed_when_unix`, `speed_score`, `speedtest_label` | "942 Mbps down, 419 Mbps up, 12 ms"; caption "Dec 19, 5:30 PM, score 60 of 60". Zero is "--"; latency left out if null or 0. No test yet (label "no result"): "No result", caption "Run a speed test in the TP-Link Deco app." No answer: "Not reported" |
| 8 | Fixed WAN port | `snap.fixed_wan_port` | text |
| 9 | MAC clone | `snap.mac_clone` | text |
| 10 | IPTV / VLAN | `snap.iptv_vlan` | text |
| 11 | DDNS | `snap.ddns` | text |
| 12 | QoS bandwidth | `snap.qos_down`, `snap.qos_up` | "2.5 Gbps down, 1.3 Gbps up", with 1024 kbps as 1 Mbps (NRM-060). "Change" opens a form with both rates and the word QOS, only while QoS is on |
| 13 | DPI / AI-QoS | `snap.dpi_qos` | text; if reported, it opens its [page](#changes) |
| 14 | Internet backup | `snap.internet_backup` | text |
| 15 | VPN client | `snap.vpn_client` | text |

There is no button that starts a speed test.

**Local network**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | Network | `snap.network_name` | text |
| 2 | Mode | `snap.mode` | `modeLabel` |
| 3 | Router address | `snap.lan_config`, else `snap.lan` | text |
| 4 | Address range | `snap.dhcp_pool` | text |
| 5 | UPnP | `snap.upnp` | switch |
| 6 | SIP helper | `snap.sip_alg` | switch |
| 7 | Address leases, *list* | `snap.dhcp_leases`, flag `dhcp_leases_reported` | columns Name, IP, MAC, Lease |
| 8 | Address reservations, *list* | `snap.reservations`, `reservations_reported` | Name, IP, MAC |
| 9 | Port forwarding, *list* | `snap.port_forwarding`, `port_forwarding_reported` | Service, Protocol, External, Internal ("ip:port"), Status ("Enabled", "Disabled", null "—") |
| 10 | Static routes, *list* | `snap.static_routes`, `static_routes_reported` | Name, Network ("net / mask"), Gateway, Interface, Status |

**Security**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | Client isolation | `snap.client_isolation` | switch |
| 2 | Network quality | `snap.network_quality` | text |
| 3 | HomeShield | `snap.homeshield` | text |
| 4 | Parental controls | `snap.parental` | text |
| 5 | Family Time | `snap.family_time` | text |
| 6 | Family Care | `snap.family_care` | text |
| 7 | Parental profiles, *list* | `snap.parental_profiles`, `parental_reported` | Name ("Unnamed profile"), State ("Paused" or "Active"), Limits (`profileCaption`) |
| 8 | Access control | `snap.access_control` | text |
| 9 | Access control list, *list* | `snap.access_control_list`, `access_control_list_reported` | Name, Type, MAC |
| 10 | Blocked devices, *list* | `snap.blocked_clients`, `blocked_clients_reported` | Name, Type, MAC |

**Decos**

| # | Label | Data | Format |
|---|---|---|---|
| 1 | Status light | `snap.led_schedule` | switch. Off also ends night mode |
| 2 | Night mode for the lights | `snap.led_schedule` | switch; the value as received, "On · Night mode 22:00–07:00", as caption |
| 3 | Scheduled restart | `snap.reboot_schedule` | text |
| 4 | Auto-update | `snap.auto_update` | text |
| 5 | Firmware | `snap.units[].need_upgrade`, `new_version` | "Loft can update to 1.3.6", one line per Deco; "Up to date"; caption "Install it from the TP-Link Deco app." when there is one; "Not reported" if `units_reported` is false |
| 6 | Wireless backhaul | `snap.wireless_link` | text |
| 7 | Monthly report | `snap.monthly_report` | switch, asks before it goes off. No row when it is empty |
| 8 | System time | `snap.timezone` | text |

`snap.firmware_list` is not shown: the app never sends that read (WCT-170), so a real Deco leaves it empty. Row 5 uses what each Deco reports.

**This app**

| # | Label | Value |
|---|---|---|
| 1 | Appearance | C-02 |
| 2 | About Deco | "Version 0.2.0"; opens About Deco |

**Values of a list row**

| Case | Shows | Opens a page |
|---|---|---|
| Reported, with entries | the count and the name of the only entry: "1, Workstation"; for more, the count | yes |
| Reported, empty | "None" | only Address reservations and Static routes, where the first entry can be added |
| Not reported | "Not reported" | no |

**A list page**: Back, the label as title, the count below it ("1 entry", "4 entries", "None", "Not reported"), then the entries as a table (C-17). Parental profiles and the two device lists are short enough for a phone; the others scroll sideways in their own region.

### Changes

The router settings with a switch have their names in `src/lib/setting-names.ts`. Fast roaming and Beamforming ask first (C-21): "Wi-Fi drops for a short time for every wireless device, also for this one if it uses Wi-Fi. They connect again by themselves." So does turning the monthly report off: "Turning off the monthly report may delete saved reports from earlier months."

| Page | Above the table | In each row |
|---|---|---|
| Address reservations | "Reserve an address": a form with MAC address and IP address | "Change" (a form with the address), "Remove" |
| Static routes | "Add a route": a form with Name, Network, Mask and Gateway, and the text "Only networks behind another device at home, such as 10.20.0.0 with the mask 255.255.255.0." | "Change", "Turn off" or "Turn on", "Remove" |
| Blocked devices | | "Unblock" |
| DPI / AI-QoS, a page of its own | Each kind of app with its priority (pill) and a switch. A priority that another one has is swapped with it | Below: "Turn off DPI / AI-QoS", with the text that this also ends the limits of QoS bandwidth and that only the TP-Link app can turn it on again |

- The column with the buttons is called "Change". It is there only while the data is live and the Deco uses a form that the app knows; otherwise the reason stands above the table.
- All changes of one list share one place for "Sending…", "Confirmed by the Deco" and a refusal, above the table.
- **An unclear change** keeps its note where it was made. If that is not a row of Settings, the note also stands at the top of Settings, so that it can be cleared when the device is gone.

## Messages

Requirements: UI-801, UI-802.

| # | Part | Data | Format |
|---|---|---|---|
| 1 | Title, body 500, 600 if unread | `snap.messages[].title` | See below |
| 2 | Detail, caption, wraps | `snap.messages[].detail` | text; left out if empty |
| 3 | Time, right | `snap.messages[].time_unix`, `read` | `formatTimestamp`; "New, Dec 19, 5:30 PM" if unread; left out if 0 |
| 4 | Note under the list | static | "Read-only. Approving requests stays in the Deco mobile app." |

Title: `new_client` becomes "New device joined", `firmware_upgrade` becomes "Firmware update available". Any other value made only of lower-case letters, digits and underscores gets spaces for underscores and a capital first letter. Anything else is shown as received. Empty: "Message".

Order as received. Rows are an `<ul>`, not clickable; reading here does not mark anything as read on the Deco.

**Empty**: `snap.messages_reported` false: "Not reported", with "Deco does not ask for messages, because reading them might mark them as read." This is what a real Deco shows for now: the app does not send the read (WCT-162). List empty and `snap.message_count` above 0: "3 messages" with caption "The Deco reported a count but no text." List empty and count 0: "No messages".

## Connection

Requirements: UI-901 to UI-916. In a browser, [07](07-web.md#where-the-login-is-kept) changes some texts.

While there is data, Connection is a panel. Without data, or when the user must decide something, it is a page without a menu.

### Panel

| # | Label | Data | Format |
|---|---|---|---|
| 1 | "Connection" (`<h2>`), the state word below | `connectionView` | |
| 2 | Deco address | `snap.host` | copy |
| 3 | Account | `login.email` | "Not saved" without a saved login; caption "This device cannot save the password. You will need it again next time." if `login_not_saved` |
| 4 | Last update | `snap.pulled_at_unix` | `formatClockTime` |
| 5 | Auto-refresh | local | switch, caption "Every 30 s, while Deco is on screen" |
| 6 | Log | `callSummary`; "No calls yet" | opens Settings at Log |
| 7 | Buttons | | the first that fits the state, then Disconnect, then Forget saved login |

| State | First button |
|---|---|
| Connected, Refreshing, Connecting, Stale, Waiting | "Pause", with "Lets the TP-Link Deco app sign in." |
| Paused | "Resume" (primary) |
| Not reachable, Failed | "Try again" (primary) |
| Locked, Identity changed | none |

Disconnect needs no confirmation; it clears the data and keeps the login. Forget saved login exists only when `login.host` does, and asks first (C-21).

Auto-refresh is the only switch that is not a router setting. It changes this app alone.

### Pages without a menu

One column in the middle, 400px for the form and 480px for the others, title style. On phones it starts 24px below the page bar, so that the button stays in view above the keyboard as far as possible. Every one ends with the links "Log" and "About Deco", 18px apart, 24 with touch.

**Sign-in**: "Connect to your Deco"

| # | Field | Data | Behaviour |
|---|---|---|---|
| 1 | Deco address | `login.host` as start value; `found[].ip`, `found[].model` | C-19, placeholder "Select or type an address", `autocomplete="off"` |
| 2 | Account email | `login.email` as start value | `type="email"`, `autocomplete="username"`. Do not block unusual addresses; check only that it is not empty |
| 3 | Account password | never prefilled, never returned by the backend | `type="password"`, `autocomplete="off"`; button "Show password" / "Hide password" acts only on what the user typed. Cleared from state right after Connect is sent |
| 4 | Help text | static | With a saved login for this address and email: "Saved on this device. Leave the password blank to use it." Otherwise: "Used only to sign in. Stored in this device's secure storage." If the store is missing or locked: "This device cannot save the password. You will need it again next time." |
| 5 | Connect | command `connect` | Primary. Enter submits. While connecting: "Connecting…", fields read-only |
| 6 | Forget saved login | command `forget_login` | Outline. Only when `login.host` exists. Asks first (C-21) |

Validation on submit, shown under the field and linked with `aria-describedby`, focus on the first error: "Enter the Deco address.", "Enter the account email.", "Enter the account password." The last one does not apply when the saved login matches. The typed address and email stay after an error.

**The others**

| State | Title and text | Actions |
|---|---|---|
| Failed | The sign-in form with a red note: "Connection failed", `snap.error` | "Connect" |
| Locked | "Enter the password again". Red note: "Sign-in stopped", `snap.error`, then "Nothing will be tried again until you enter the password, because repeated attempts can lock the account." Then the account and "Deco at {address}" as text with a "Change" button that shows both fields, and the password field with the focus. Help: "Nothing is sent until you press Connect." The saved password must not be reused, and blank is not accepted | "Connect", "See the last reading" |
| Paused | "Paused". "The TP-Link Deco app can sign in now." | "Resume" (primary), "Disconnect" |
| Waiting | "The TP-Link Deco app is using the Deco". "Trying again in 0:42." from `snap.connection.retry_at_unix`. "Only one app can be signed in at a time. Close the other app, or pause Deco to keep using it." | "Pause". No button for an earlier try: the session refuses it (SES-025) |
| Not reachable | "Can't reach your Deco", the advice of C-14, then account and address with "Change", which opens the sign-in form. Never counted as a refused password | "Try again" (primary) |
| Unsupported | "This Deco is not supported". "It accepts only a TLS connection, which this app cannot use yet." Account and address | "Try another address" (primary): the sign-in form with an empty address and the focus there |
| Identity changed | "Check this Deco's identity". Red note: "No password was sent", "The Deco at this address showed another identity than before." Then "This happens after a factory reset or a replacement. It can also mean that another device is answering at this address." Then "Known fingerprint" `snap.connection.old_fingerprint` and "New fingerprint" `new_fingerprint`, monospace, wrapped, copy | "Stay disconnected" (first, with the focus), "Trust this Deco" (asks first, C-21), "See the last reading" |

After "Trust this Deco" nothing is sent. The sign-in form follows, and the user presses Connect.

## Log

Requirement: UI-909. What the app asked the router. It works in every state.

**In Settings** it is the last section, because it is the longest. The links in the Connection panel and in the strip open Settings at this section.

**As a page** it exists only where there is no menu and so no Settings: the sign-in page and the other pages without data. Their link "Log" opens it, with Back. There it matters most, because it says why a sign-in failed.

Both show the same: "What Deco asked your router, newest first. 7 ok, 1 failed.", the button "Copy log", and an `<ol>` with two lines per call on every screen size:

```
18:29:51  client_list 0x4012                                            ok
          123161 bytes · 8600 ms (pause 100, answer 2500, 15 more parts 6000)
```

| Part | Data | Format |
|---|---|---|
| Time | `snap.log[].when` | `callTime`, monospace, muted |
| Call | `snap.log[].endpoint` | monospace; breaks after an underscore, never inside a word |
| Result | `snap.log[].ok` | "ok" muted, or "error" in `--destructive` with an icon |
| Note, second line | `snap.log[].note` | monospace, muted, wraps |

- **The calls stand in a code box** that scrolls by itself and holds all of them; the app keeps the last 100. Surface `--muted`, 1px `--border`, radius 10, text `code`. A failed call has the surface `--danger-surface` over the whole width of the box: do not reserve room for a scrollbar (`scrollbar-gutter`), use a thin one.
- **More below** shows as a fade of 24px into the surface at the lower edge, so that no line looks cut. At the end of the log nothing is faded.
- **The box is never taller than the window.** Heading, sentence, button and box together fit between the page bar and the lower edge, on phones above the menu. With few calls the box is only as high as they are. In a very low window it keeps 160px.
- The box scrolls up and down only: long notes wrap. It is a `role="region"` named "Log" and takes the focus while there is something to scroll, so that the arrow keys work. At its end the page scrolls on.
- New calls appear at the top. If the box is scrolled, keep its position, so that the lines being read do not move.
- The note of a read holds its size, its whole time and where that time went, in milliseconds. Pause is the app's own waiting, answer is the time to the first part, and "asked twice" follows a refusal.
- Summary: "1 call", "4 calls", or "3 ok, 1 failed". "Copy log" copies all calls: time, call, note and result with tabs between them, one call per line.
- Empty: "No calls recorded yet.", without the button.

## About Deco

Requirement: UI-951. Works in every state. Back, "About Deco", then "Deco shows information from your router. It changes only the settings listed here, and only when you use their switch."

| # | Label | Value (static unless noted) |
|---|---|---|
| 1 | Version | `version` of `package.json`, put in when the app is built |
| 2 | Settings it can change | the names of all switches: "Night mode for the lights, Fast roaming, Beamforming, Client isolation, UPnP, SIP helper"; an access point leaves out the last three. Then the changes that are more than a switch of the network, such as "Guest network" and "Blocked devices" |
| 3 | Data source | "TMP channel over SSH" |
| 4 | Refresh | "When it connects, every 30 s, and when you press Refresh. The client list every 2 min." or, with auto-refresh off, "When it connects and when you press Refresh." |

## Not drawn yet

These follow the text here and the components in 04. The mock app does not show them, so show them to the owner when they are built:

- a change with an unclear result, and a step the app refuses (C-23, C-14)
- the address list without a result (C-19)
- a login that cannot be saved
- a list page, the group "Deco not reported", and "Not reported" in a filter

## Needs new data

Ideas that the snapshot cannot support. **Do not build these and do not show placeholders.**

| Idea | Missing |
|---|---|
| Signal bars or dBm per device | No signal field in `UiClient` |
| "Ethernet" or "Wireless" on the connectors | No link type per unit. `snap.units[].signal` gives levels only |
| Signal in dBm per Deco | Only levels 0 to 3 or so are parsed |
| Time connected per device | No timestamp or duration |
| Usage charts, monthly report | No history. The app keeps only the last snapshot |
| Data used per device | Only current rates |
| Wi-Fi security mode, hidden network flag | Not in `UiWifiBand` |
| Preferred Deco or band per device, mesh setting per device | Not in `UiClient` |
| WPS state | Only mentioned inside the `snap.network_quality` text |
| Internet uptime, outage history | Not read |
| Firmware release notes | Only the version is read |
| Separate WAN type and WAN address | Joined in the `snap.wan` string. The mock app shows only an address; separate fields would allow both |
| Signal levels as numbers | Joined in the `snap.units[].signal` string |
