# 03. Layout and navigation

## Window shell

```
960 x 640
+----------+-----------------------------------------------------+
| [#] Deco | Overview          (o) Connected  Updated 18:30:00 @ |  56  page bar <header>
|----------+-----------------------------------------------------|
| Overview | [ banner, only when there is something to say ]     |  auto
| Clients  |-----------------------------------------------------|
| Deco un. |                                                     |
| Network  |  page content, the only part that scrolls           |
|  Wi-Fi   |                                                     |
|  ...     |                                                     |
|----------|                                                     |
| host     |                                                     |
| account  |                                                     |
| [S|L|D]  |                                                     |
+----------+-----------------------------------------------------+
   208                          752
```

| Region | Element | Size | Rule |
|---|---|---|---|
| Root | `div`, CSS grid, `height: 100dvh`, no page scroll | columns `208px 1fr`; `240px 1fr` from 1200px | Set `min-width: 0` on both columns |
| Sidebar | `<nav aria-label="Main">` plus footer | full height, 1px right hairline | Nav part scrolls if it must; footer never does |
| App row | mark 20px, "Deco" | 56px high, 20px left inset | Not a link |
| Nav item | `<button>` | 36px high, 8px side margin, 12px inner padding | See C-01 |
| Group label | `<h2>` caption | 12px top, 4px bottom padding | "Network", "App" |
| Footer | host, account, appearance | 1px top hairline, 8px padding | About 94px high |
| Page bar | `<header>` (banner landmark) | 56px, 1px bottom hairline, side padding as page | `<h1>` left, status right |
| Banner slot | `div` | full width, inside page padding, 12px above | See C-14 |
| Content | `<main id="content" tabindex="-1">` | fills the rest, `overflow: auto` | Scroll position resets on screen change |

Do not use Solid UI's `sidebar.tsx`. It is 733 lines, sets a cookie, binds Ctrl/Cmd+B and turns into a sheet under 768px. A plain `<nav>` does the job.

**Cross-platform.** Use the system title bar (window title "Deco"). Draw no window buttons and no drag region. Do not style scrollbars; reserve space with `scrollbar-gutter: stable` on the content and list panes, because Windows and Linux scrollbars take width. If WebKitGTK ignores the property, nothing breaks.

## Breakpoints

Viewport width in CSS pixels. Minimum window is 860x600.

| Name | Width | Sidebar | Split list | Detail pane | Overview |
|---|---|---|---|---|---|
| rail | under 720 (only through text or display scaling) | 56px icons, labels become tooltips and accessible names | list above detail, one column | full width | one column |
| small | 720 to 899 | 208 | 312 | 340 at 860 | one column, 604 at 860 |
| default | 900 to 1199 | 208 | 340 | 412 at 960 | one column, 704 at 960 |
| wide | 1200 and up | 240 | 416 | 624 at 1280, 704 maximum | two columns, gap 48: left `1fr`, right `clamp(340px, 38%, 440px)` |

| At this window | Main column | Content width | Overview columns |
|---|---|---|---|
| 860 | 652 | 604 | 604 |
| 960 | 752 | 704 | 704 |
| 1280 | 1040 | 976 | 557 + 371 |
| 1440 | 1200 | 1136 | 656 + 432 |
| 1920 | 1680 | 1200 (maximum) | 712 + 440 |

These widths were checked with a throwaway HTML mock at 860x600, 960x640, 1280x800 and 1440x900 in Chromium. All ten nav items fit without scrolling at 600px height.

Single-column screens (Wi-Fi, Internet, Security, Messages, Connection, About) use a 704px maximum, left aligned. Tables on Local network may use 960px. Extra space stays empty on the right; do not centre.

Height: below 640px only the content scrolls. At 860x600 Overview shows verdict, figures, map and the Internet row without scrolling.

## Navigation

| Group | Item | Accessible name | Badge | Shortcut (Cmd on macOS) |
|---|---|---|---|---|
| (none) | Overview | Overview | | Ctrl+1 |
| | Clients | Clients | | Ctrl+2 |
| | Deco units | Deco units | | Ctrl+3 |
| Network | Wi-Fi | Wi-Fi | | Ctrl+4 |
| | Internet | Internet | | Ctrl+5 |
| | Local network | Local network | | Ctrl+6 |
| | Security | Security | | Ctrl+7 |
| App | Messages | "Messages, 2 unread" | unread count from `snap.messages[].read`; hidden at 0; "99+" above 99 | Ctrl+8 |
| | Connection | "Connection" or "Connection, needs attention" | 8px dot, `--warn` or `--destructive`, when the state is not connected, connecting or signed out | Ctrl+9 |
| | About | About | | Ctrl+0 |

- **Start screen:** Connection when there is no saved login. With a saved login, start on Overview, which shows "Connecting" (today's app starts on Services and jumps later; the new one does not jump).
- After a successful manual Connect from the Connection screen, go to Overview once. Never navigate on later refreshes or on failure.
- All items stay usable when signed out. Data screens then show the "Not connected" empty state (C-13).
- Links inside screens (for example "All clients") call the same navigation function. There are no URLs.
- Screen changes move focus to the `<h1>` (`tabindex="-1"`) only when they come from a link inside content. From the sidebar or a shortcut, focus stays where it is.

## Page bar status

Right side, in this order: dot, state word, time, planned Pause button, Refresh button.

| State | Dot | Word | Time text |
|---|---|---|---|
| Signed out | idle | "Signed out" | none |
| Connecting | idle | "Connecting" | none |
| Connected | ok | "Connected" | "Updated 18:30:00" |
| Refreshing | ok | "Refreshing" | keeps the last time |
| Stale | warn | "Out of date" | "Updated 18:30:00" |
| Failed | destructive | "Connection failed" | "Updated 18:30:00" if there is data |
| Locked, planned | destructive | "Sign-in stopped" | if there is data |
| Paused, planned | warn | "Paused" | if there is data |
| Waiting for phone app, planned | warn | "Waiting" | if there is data |
| Identity changed, planned | destructive | "Not trusted" | if there is data |
| Unsupported, planned | destructive | "Not supported" | none |

Time is `formatClockTime(snap.pulled_at_unix)`. If it is null, leave it out. When the date is not today, show `formatTimestamp` instead, so yesterday's data is not mistaken for today's.

## State function

One pure function `connectionView(snap, local, now)` decides the state. Everything else reads its result. First match wins.

| Order | State | Condition today |
|---|---|---|
| 1 | Planned states | `planned.connection.state` says so |
| 2 | Connecting | `snap.status` is `connecting` |
| 3 | Failed | `snap.status` is `failed` |
| 4 | Signed out | `snap.status` is `disconnected` or unknown |
| 5 | Refreshing | `connected` and a `pull` is in flight (local flag, cleared by the next snapshot or after 30 s) |
| 6 | Stale | `connected` and now minus `snap.pulled_at_unix` is over 60 s with auto-refresh on, or over 300 s with it off |
| 7 | Connected | otherwise |

- Evaluate "stale" every 5 s with one timer. Auto-refresh stops while the window is hidden, so when it becomes visible again, refresh first and wait 5 s before showing "Out of date".
- `snap.sync_summary` not empty is a separate notice (C-14) and can appear together with Connected.
- Data is kept on Failed: only Disconnect clears it (`desktop/src-tauri/src/lib.rs`). "There is data" means `snap.pulled_at_unix` is not null.
- Today a rejected password and a lockout also arrive as `failed`, with text in `snap.error`. Show that text as it is. Do not parse it to guess the planned states.

## Planned connection contract

Proposal for the connection rewrite. **None of this exists in `types.ts` today.**

| Path | Type | Meaning |
|---|---|---|
| `planned.connection.state` | `"locked" \| "paused" \| "waiting" \| "host_key_changed" \| "unsupported" \| ""` | Empty when none applies |
| `planned.connection.retry_at_unix` | number or null | Next automatic try, for "waiting" |
| `planned.connection.old_fingerprint` | string | SHA-256 fingerprint trusted before |
| `planned.connection.new_fingerprint` | string | SHA-256 fingerprint offered now |

| Planned command | Used by | Note |
|---|---|---|
| `pause_session` | Pause | Ends the SSH session, keeps the last data and the login |
| `resume_session` | Resume, "Try now" | |
| `trust_host_key` | "Trust this Deco" | Must send the fingerprint that was shown, so another key cannot be accepted by accident |

These are local session decisions, not router writes. The user approved them (README, decision 4) and `CLAUDE.md` lists them. The capability file changes when they are built.

## Old-to-new mapping

Every value on today's nine screens. "Overview" and so on are the new screens; details are in [05](05-screens.md).

### From the shell

| Today | Data | New place |
|---|---|---|
| Sidebar status text and dot | `snap.status`, `snap.host` | Page bar (state); sidebar footer (host) |
| "Updated HH:MM:SS" | `snap.pulled_at_unix` | Page bar, every screen |
| "Refresh data now" button | command `pull` | Page bar, every screen, and Connection |
| Settings menu: appearance | local | Sidebar footer |
| Settings menu: auto-refresh | local | Connection, section "Refresh" |
| Auto-navigation when the log is not empty | `snap.log` | Replaced by the start-screen rule above |

### From Dashboard

| Today | Data | New place |
|---|---|---|
| Error alert | `snap.error` | Banner, every screen |
| App channel warning | `snap.sync_summary` | Banner, every screen |
| Internet | `snap.internet` | Overview verdict; Internet, "Status" |
| WAN | `snap.wan` | Overview "Internet address"; Internet, "WAN" |
| Gateway | `snap.gateway` | Internet |
| DNS | `snap.dns` | Internet |
| LAN | `snap.lan` | Local network (fallback for "LAN IP") |
| Mode | `snap.mode` | Overview, "Details" |
| Network | `snap.network_name` | Overview, "Details" |
| Deco units n/m online | `snap.units`, `snap.units[].online`, `snap.units_reported` | Overview summary line |
| Clients n/m online | `snap.clients`, `snap.clients[].online`, `snap.clients_reported` | Overview summary line; Clients |
| Main Wi-Fi | `snap.ssid` | Overview, "Details"; Wi-Fi |
| CPU / RAM | `snap.cpu`, `snap.mem` | Overview, "Details" |
| QoS bandwidth setting | `snap.qos_down`, `snap.qos_up` | Internet |
| Last speed test | `snap.speed_down`, `snap.speed_up`, `snap.speed_ping`, `snap.speedtest_label`, `snap.speed_score`, `snap.speed_when_unix` | Overview, "Details" (short); Internet, "Last speed test" (full) |
| Parental controls | `snap.parental` | Security |

### From Deco Units

| Today | Data | New place |
|---|---|---|
| Name (or fallback), indent | `snap.units[].nickname`, `snap.units[].main`, `snap.units[].depth` | Deco units list and detail; map |
| Model, MAC, firmware, hardware | `snap.units[].model`, `snap.units[].mac`, `snap.units[].firmware`, `snap.units[].hardware` | Deco units detail |
| IP | `snap.units[].ip` | Deco units list and detail |
| Signal | `snap.units[].signal` | Deco units detail; map caption |
| CPU / RAM, Down, Up | `snap.units[].cpu`, `snap.units[].mem`, `snap.units[].down_kbps`, `snap.units[].up_kbps` | Deco units detail; rates also in the list |
| Update badge | `snap.units[].need_upgrade`, `snap.units[].new_version` | Deco units list badge and detail; Overview count |
| Online / Offline, Main / Satellite | `snap.units[].online`, `snap.units[].main` | Deco units list and detail; map |
| Wireless backhaul | `snap.wireless_link` | Deco units, "All Decos" |
| Unit LEDs | `snap.led_schedule` | Deco units, "All Decos" |
| Auto-update | `snap.auto_update` | Deco units, "All Decos" |
| Scheduled reboot | `snap.reboot_schedule` | Deco units, "All Decos" |
| System time | `snap.timezone` | Deco units, "All Decos" |
| Firmware list | `snap.firmware_list[].model`, `snap.firmware_list[].hardware`, `snap.firmware_list[].current_version`, `snap.firmware_list[].new_version`, `snap.firmware_list[].need_upgrade`, `snap.firmware_reported` | Deco units, "All Decos", "Firmware" |

### From Clients

| Today | Data | New place |
|---|---|---|
| Name, Type | `snap.clients[].name`, `snap.clients[].kind` | Clients list and detail; type is also an icon |
| Connection, unit name | `snap.clients[].interface`, `snap.clients[].unit_mac` | Clients list line 2 and detail |
| IP, MAC, Private MAC | `snap.clients[].ip`, `snap.clients[].mac` | IP in list and detail; MAC and "Private MAC" in detail |
| Down, Up | `snap.clients[].down_kbps`, `snap.clients[].up_kbps` | Clients list and detail; Overview |
| Priority, Paused, Offline | `snap.clients[].enable_priority`, `snap.clients[].internet_paused`, `snap.clients[].online` | Badges in list; rows in detail |
| Search, unit filter, status filter, "Showing X of Y", sorting by 7 columns | local | Clients toolbar, all kept |
| Blocked Clients | `snap.blocked_clients[].name`, `snap.blocked_clients[].mac`, `snap.blocked_clients[].kind`, `snap.blocked_clients_reported` | Clients, group "Blocked"; Security |

### From Wi-Fi

| Today | Data | New place |
|---|---|---|
| SSID, Guest, IoT, MLO | `snap.ssid`, `snap.guest`, `snap.iot`, `snap.mlo` | Wi-Fi, "Networks" |
| Band rows | `snap.wifi_bands[].label`, `snap.wifi_bands[].ssid`, `snap.wifi_bands[].channel`, `snap.wifi_bands[].width`, `snap.wifi_bands[].enabled`, `snap.wifi_bands[].guest_ssid`, `snap.wifi_bands[].guest_on` | Wi-Fi, "Bands" |
| Fast Roaming, Beamforming, Client Isolation | `snap.fast_roaming`, `snap.beamforming`, `snap.client_isolation` | Wi-Fi, "Radio behaviour" |

### From Network

| Today | Data | New place |
|---|---|---|
| IPv6, Secure DNS | `snap.ipv6`, `snap.doh` | Internet |
| IPTV / VLAN, Fixed WAN Port, MAC Clone, DDNS | `snap.iptv_vlan`, `snap.fixed_wan_port`, `snap.mac_clone`, `snap.ddns` | Internet |
| VPN Client, Internet Backup, DPI / AI-QoS | `snap.vpn_client`, `snap.internet_backup`, `snap.dpi_qos` | Internet |
| UPnP, SIP ALG | `snap.upnp`, `snap.sip_alg` | Local network |
| LAN IP, DHCP Pool | `snap.lan_config`, `snap.lan`, `snap.dhcp_pool` | Local network |
| DHCP Leases | `snap.dhcp_leases[].name`, `snap.dhcp_leases[].ip`, `snap.dhcp_leases[].mac`, `snap.dhcp_leases[].lease_time`, `snap.dhcp_leases_reported` | Local network |
| DHCP Reservations | `snap.reservations[].name`, `snap.reservations[].ip`, `snap.reservations[].mac`, `snap.reservations_reported` | Local network |
| Port Forwarding | `snap.port_forwarding[].name`, `snap.port_forwarding[].protocol`, `snap.port_forwarding[].external_port`, `snap.port_forwarding[].internal_ip`, `snap.port_forwarding[].internal_port`, `snap.port_forwarding[].enabled`, `snap.port_forwarding_reported` | Local network |
| Static Routes | `snap.static_routes[].name`, `snap.static_routes[].network`, `snap.static_routes[].mask`, `snap.static_routes[].gateway`, `snap.static_routes[].interface`, `snap.static_routes[].enabled`, `snap.static_routes_reported` | Local network |

### From Security, Messages, Services, About

| Today | Data | New place |
|---|---|---|
| HomeShield, Network Quality, Access Control, Family Time, Family Care | `snap.homeshield`, `snap.network_quality`, `snap.access_control`, `snap.family_time`, `snap.family_care` | Security |
| Parental profiles | `snap.parental_profiles[].name`, `snap.parental_profiles[].client_count`, `snap.parental_profiles[].filter_level`, `snap.parental_profiles[].time_limits_enabled`, `snap.parental_profiles[].bed_time_enabled`, `snap.parental_profiles[].off_time_enabled`, `snap.parental_profiles[].internet_blocked`, `snap.parental_reported` | Security |
| Access Control List | `snap.access_control_list[].name`, `snap.access_control_list[].mac`, `snap.access_control_list[].kind`, `snap.access_control_list_reported` | Security |
| Blocked Clients | as in Clients | Security |
| Messages | `snap.messages[].title`, `snap.messages[].detail`, `snap.messages[].time_unix`, `snap.messages[].read`, `snap.message_count`, `snap.messages_reported` | Messages |
| Read-only note | static | Messages |
| Deco address, discovery | `login.host`, `found[].ip`, `found[].ssid` | Connection |
| Account email, password entry, "Saved" text | `login.email`, `login.host` | Connection |
| Connect, Disconnect, Forget saved login | commands | Connection |
| TMP call log | `snap.log[].when`, `snap.log[].endpoint`, `snap.log[].note`, `snap.log[].ok` | Connection, "TMP call log" |
| Data source, Writes, Refresh | static | About |

Not shown today and not needed: `snap.client_filter` (the filter is local). Newly used: `snap.units[].parent_mac` for the map and "Connected through".

## Future phone layout

**Not part of this build.** Recorded so today's structure does not block it. Based on the phone reference images.

- Under 600px the sidebar becomes a bottom tab bar, 56px plus safe area: Overview, Clients, More. "More" lists the other eight destinations in the same groups.
- The split view shows the list first; choosing a row pushes the detail with a Back button.
- Overview is one column. The map becomes the tree list (C-08) at three or more columns.
- Rows grow from 44 to 52px and side padding falls to 16px.
- What to do now: keep list and detail as separate components, never rely on hover, keep touch targets at 24px or more.
