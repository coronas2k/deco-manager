# 05. Read catalogue

This file lists every read that the original software sends or has tried, with the reply fields. It is the main reference for a read-only monitor. How to decode, combine and format the values is in [06](06-normalisation.md). How often to read is in [07](07-polling-and-caching.md).

Field types and values are those of the test model, an M4R v2 with firmware 1.8.2 (DEV), unless another source is named. Example values are synthetic.

## 1. General rules

- **RD-001** [READ-ONLY-SAFE · P1] A read is a request with one of the opcodes below. Unless the table names a body, the body is empty. The answer is a JSON object with `error_code` and `result`; the fields below are inside `result` ([03](03-framing-and-exchange.md)).
- **RD-002** [READ-ONLY-SAFE · P1] Treat every field as optional. Models and firmware versions leave keys out, add keys and change types. A missing field means "not reported". It is never treated as zero, false or empty without a rule in [06](06-normalisation.md).
- **RD-003** [READ-ONLY-SAFE · P1] Unknown keys MUST be ignored for display and MUST NOT cause an error.
- **RD-004** [READ-ONLY-SAFE · P1] A read that answers status 12 does not exist on this firmware. The feature is hidden, not shown as broken. A read that answers error code 1 rejects the empty body or belongs to a missing module; it is not repeated.
- **RD-005** [READ-ONLY-SAFE · P1] Do not decide by the feature list from `0x4001` whether a feature exists. With an empty body the test model lists very few components. The vendor app sends its role and user name and receives more (INF). Ask for the read itself instead.
- **RD-006** [READ-ONLY-SAFE · P1] Each read has a privacy class. Values of class S (secret) MUST NOT be cached beyond their use, logged, or put into any general data object. Values of class P (personal) MUST NOT be logged and stay on the machine.

| Class | Contents |
|---|---|
| N | technical values without a personal link |
| P | names, MAC addresses, IP addresses, use of the network |
| S | passwords or key material, possibly inside a larger reply |

- **RD-007** [READ-ONLY-SAFE · P1] Several ordinary looking reads contain secrets on some firmware: `0x4009`, `0x400C`, `0x4006`, `0x40D0`. Remove the secret fields when the reply is parsed, before any other code sees it.

## 2. Index of reads in use

Tier: **fast** and **slow** as in [07](07-polling-and-caching.md); **demand** = only while a screen that needs it is open or the user asks; **write** = only as snapshot or check of a change.

| Opcode | Contents | Tier | Class | Section |
|---|---|---|---|---|
| `0x4001` | feature list, operating mode, region | slow, and once after login | N | 3.1 |
| `0x4004` | IPv4 connection | slow | P | 3.4 |
| `0x4006` | IPv6 connection | slow | S | 3.5 |
| `0x4009` | wireless networks | slow | S | 3.6 |
| `0x400C` | internet status, both protocols | fast | S | 3.3 |
| `0x400F` | mesh units | fast | P | 3.2 |
| `0x4012` | clients | fast | P | 3.7 |
| `0x4014` | speed of each client | fast | P | 3.7 |
| `0x4018` | blocked clients | slow | P | 3.8 |
| `0x401A` | status light | slow | N | 3.9 |
| `0x4029` | parental control profiles | write | P | 3.13 |
| `0x40B0` | port forwards | slow | P | 3.10 |
| `0x40C0` | address reservations | slow | P | 3.8 |
| `0x40D0` | dynamic DNS | slow | S | 3.10 |
| `0x40E0` | monthly report | demand, never cached or stored | P | 3.12 |
| `0x4208` | fast roaming | slow | N | 3.6 |
| `0x420D` | VLAN | slow | N | 3.11 |
| `0x4211` | LAN address | slow | P | 3.9 |
| `0x4213` | DHCP server | slow | P | 3.9 |
| `0x4215` | WPS state | slow | N | 3.6 |
| `0x4219` | QoS bandwidth | slow | N | 3.12 |
| `0x421B` | beamforming | slow | N | 3.6 |
| `0x421D` | SIP helper | slow | N | 3.10 |
| `0x4222` | monthly report switch | slow | N | 3.12 |
| `0x4224` | IPTV | slow | N | 3.11 |
| `0x4226` | MAC clone | slow | P | 3.11 |
| `0x422F` | speed of each unit | fast | N | 3.2 |
| `0x4230` | IPv6 firewall rules | slow | P | 3.5 |
| `0x4234` | IPv6 addresses of clients | demand, only while IPv6 is on | P | 3.5 |
| `0x423D` | DHCP leases | write | P | 3.9 |
| `0x4242` | WAN port | slow | N | 3.11 |
| `0x424A` | UPnP | slow | N | 3.10 |
| `0x4293` | clients that can lend their MAC | demand | P | 3.11 |
| `0x4294` | static routes | slow | P | 3.10 |
| `0x4298` | routing table | slow | P | 3.10 |
| `0x42E0` | restart schedule | slow | N | 3.9 |
| `0x4302` | isolation switch | slow | N | 3.8 |
| `0x43C0` | ECO mode | slow | N | 3.6 |
| `0x43C2` | Wi-Fi schedule | slow | N | 3.6 |
| `0x424F` | optimisation scan | user action only | N | 3.12 |

- **RD-010** [READ-ONLY-SAFE · P1] `0x4234` makes the router ask its neighbours for their addresses (INF), so it causes network traffic. Read it only while IPv6 is on and a screen shows the result.
- **RD-011** [READ-ONLY-SAFE · P1] `0x424F` looks like a read but starts a radio scan. A read-only monitor MUST leave it out.
- **RD-012** [READ-ONLY-SAFE · P1] `0x4001` and `0x4002` contain the firmware region and hardware data. The firmware version used for gating comes from the node list ([04](04-session-lifecycle.md)).

## 3. Reply fields

"Opt." marks fields that were missing in at least one known case.

### 3.1 Feature list, `0x4001`

| Field | Type | Meaning |
|---|---|---|
| `operation_mode` | text | `Router` on the test unit |
| `component_list[]` | list of `id`, `ver_code` | feature name and version number |
| `eco_mode_status.eco_mode` | text | `off` seen |
| `eco_mode_status.wifi_schedule` | text | `ineffective`, `band24_on`, `band24_off` (last two INF) |
| `working_status` | text | `well` seen |
| `region.device` | text | two-letter region |

### 3.2 Mesh units, `0x400F` and `0x422F`

`0x400F` returns `device_list[]`:

| Field | Type | Unit, encoding | Meaning |
|---|---|---|---|
| `device_id` | text | opaque | identifier; use it to join lists |
| `nickname` | text | preset key such as `living_room`, or `custom`; some firmware sends b64 (UP) | location |
| `custom_nickname` | text, opt. | b64 | own name when `nickname` is `custom` |
| `role` | text | `master`, `slave` | main or satellite |
| `device_model` | text | | model |
| `software_ver` | text | | firmware version text |
| `ip`, `mac` | text | | LAN address |
| `bssid_2g`, `bssid_5g` | text | MAC | radio identifiers |
| `group_status` | text, opt. | `connected` when in the mesh | see NRM-031 |
| `connection_type[]` | list of text | `wired`, `band5`, `band2_4` | link to the parent; not meaningful for the main unit |
| `signal_level` | object of text | keys `band5`, `band2_4`; `"0"` to `"4"` | wireless link quality in bars |
| `inet_status` | text | `online`, `offline` | internet as seen by this unit |
| `inet_error_msg` | text | `well`, `unplugged`, `weak` and others | reason |
| `speed_diagnose` | true or false, opt. | | port speed judgement |

The entries also hold `hardware_ver`, `parent_device_id`, `master_device_id`, `bssid_sta_2g`, `bssid_sta_5g`, `product_level`, `device_type`, `topology` and several support flags. `hw_id`, `oem_id` and `device_id` identify the hardware: class P.

`0x422F` returns `device_list_speed[]` with `device_id`, `down_speed`, `up_speed` (KB/s) and `in_hnat` (true or false; meaning not known).

- **RD-020** [READ-ONLY-SAFE · P1] `group_status` can say `connected` for a unit that is restarting. It did so through an outage of almost two minutes (DEV). Do not use it as the only proof that a unit is up.

`0x4094` returns `device_list[]` with `device_id`, `signal_level` and `signal_strength` (numbers, the second in dBm) for satellites with a wireless link only. It was empty on the test unit. The software registers it but shows nothing from it.

### 3.3 Internet status, `0x400C`

| Field | Type | Meaning |
|---|---|---|
| `link_status` | text | `plugged`, `unplugged`, `unknown`: cable at the WAN port |
| `speed_diagnose` | true or false, opt. | port speed judgement |
| `vlan.support_tag_802_1q` | true or false | |
| `ipv4.connect_type` | text | connection type in use |
| `ipv4.auto_detect_type` | text | type the router detected |
| `ipv4.dial_status` | text | `disconnected`, `connecting`, `connected`, `disconnecting`, `unknown` |
| `ipv4.inet_status` | text | `online`, `offline` |
| `ipv4.error_code` | number | 0 when well; -2103 and 1 seen while the cable was out (DEV) |
| `ipv4.enable_auto_dns` | true or false | |
| `ipv4.ip_info` | object | `ip`, `mask`, `gateway`, `dns1`, `dns2`, `mac` |
| `ipv4.user_info` | object, opt. | **secret**: on PPPoE it holds the provider account with the password in clear text (DEV) |
| `ipv4.service_info` | object, opt. | `enable`, `service_name`, `server_name`, plain text |
| `ipv6.*` | same shape | while IPv6 is off: status `unknown`, error code 1 |

- **RD-030** [READ-ONLY-SAFE · P1] Delete `user_info` when this reply is parsed. No feature needs it.
- **RD-031** [READ-ONLY-SAFE · P2] `link_status` once stayed `plugged` after the cable was pulled (DEV). It is a hint, not proof.

### 3.4 IPv4 connection, `0x4004`

| Field | Type | Meaning |
|---|---|---|
| `wan.dial_type` | text | `dynamic_ip`, `static_ip`, `pppoe`; also known: `l2tp`, `pptp`, `dslite`, `v6_plus`, `ocn` (INF) |
| `wan.enable_ping` | true or false | **true means that pings from the internet are ignored** (DEV) |
| `wan.support_mtu_size` | true or false, opt. | |
| `wan.mtu_size` | number | bytes |
| `wan.enable_auto_dns` | true or false | |
| `wan.user_info.username` | text, opt. | PPPoE account, plain text on the test model; no password key here |
| `wan.service_info` | object, opt. | PPPoE service data |
| `wan.ip_info` | object | `ip`, `mask`, `gateway`, `dns1`, `dns2`, `mac` |
| `lan.ip_info` | object | `ip`, `mask`, `mac` |

### 3.5 IPv6

`0x4006` returns exactly `{"enable_ipv6": false}` while IPv6 is off. While it is on:

| Field | Type | Meaning |
|---|---|---|
| `enable_ipv6` | true or false | |
| `wan_version` | number, opt. | message version; absent on the test model |
| `wan.dial_type` | text | `pppoev6`, `dynamic_ipv6`, `6to4`, `bridge`; others exist |
| `wan.get_addr_type` | text | `auto`, `stateful`, `stateless`, `non_address` |
| `wan.enable_prefix_delegation`, `wan.enable_auto_dns` | true or false | |
| `wan.enable_share_ipv4` | true or false | IPv6 uses the PPPoE session of IPv4 |
| `wan.user_info` | object, opt. | `username`, `password`: **secret** |
| `wan.ip_info` | object | `ip`, `dns1`, `dns2` |
| `lan.assigned_type` | text | `slaac`, `dhcpv6`, `nd_proxy`, `rdnss` |
| `lan.ip` | text | router's own LAN address, may end with `/64` |
| `lan.prefix` | text | prefix that clients use |

`0x4230` returns `firewall_list_limit` (32) and `firewall_list[]` with `id` (text), `ip`, `port` (text), `protocol` (`tcp`, `udp`, `all`) and `name` (b64).

`0x4234` returns `client_list[]` with `name`, `mac`, `ip`, `client_type`. Only an empty list was seen on the device (DEV); the fields come from the vendor app (INF).

### 3.6 Wireless

`0x4009` has one object for each band, `band2_4` and `band5_1`, with these parts:

| Part and field | Type | Meaning |
|---|---|---|
| `host.enable` | true or false | main network on this band |
| `host.ssid`, `host.password` | b64 | **password is secret** |
| `host.encryption_mode` | text | `wpa2`, `wpa2+wpa`; newer models have WPA3 values |
| `host.enable_hide_ssid` | true or false | |
| `guest.enable`, `guest.ssid`, `guest.password` | | as above; the password is empty for an open network |
| `guest.encryption_mode` | text | `none`, `wpa2` |
| `guest.access_duration` | text | seconds; `"-1"` = no limit |
| `guest.remain_time` | number or text | seconds left |
| `guest.host_isolation` | true or false | true = guests cannot reach the LAN |
| `guest.need_set_vlan`, `guest.vlan_id` | | VLAN of the guest network |
| `guest.bandwidth_limit` | object | `enable`, `downstream_bandwidth`, `upstream_bandwidth`: Kbps with 1000 per Mbps, -1 = not set |
| `iot.*` | | `enable`, `ssid`, `password`, `encryption_mode`, `need_set_vlan`, `enable_wpa3` |
| `radio.channel` | text | configured channel; `"0"` = automatic |
| `radio.hwmode`, `radio.htmode` | text | for example `11ac`, `HT80` |
| `radio.enable` | true or false | |
| `backhaul.channel` | number | the channel in use |

| Opcode | Fields |
|---|---|
| `0x4208` fast roaming, `0x421B` beamforming | `enable` |
| `0x43C2` Wi-Fi schedule | `enable`, `time_begin`, `time_end`, `enable_band2_4`, `has_set_wifi_schedule`. Minutes since 00:00, router's zone |
| `0x43C0` ECO mode | `enable`, `has_set_eco_mode`, `power_mode` {`type`, `schedule_mode`, `time_begin`, `time_end`}, `duration` {`eco_mode_duration`, `led_control_duration`, `wifi_schedule_duration`}, counters of unknown unit |
| `0x4215` WPS | `scanning_time` (120 s) and `wps_list[]` {`device_id`, `wps_state` `idle` or `scanning`, `client_accessed`, `remaing_time`, `last_error_code`}. The misspelt key is the router's |

`0x4251` returns `enable_ht160` as text, and `0x42F0` returns `notice`, `bandwidth` and `auto_switch`. Both are registered but not shown, because their meaning on the test model is not clear.

### 3.7 Clients, `0x4012` and `0x4014`

`0x4012` returns `priority_count_max` (16 on the test model, 128 on an M5, UP) and `client_list[]`:

| Field | Type | Unit, encoding | Meaning |
|---|---|---|---|
| `mac` | text | upper case with hyphens (DEV) | identifier |
| `name` | text | b64 | name set by the user or guessed by the router |
| `client_type` | text | seen: `phone`, `pc`, `iot_device`, `entertainment`; `tablet` (UP) | device kind |
| `online` | true or false | | |
| `ip` | text | empty when offline | |
| `interface` | text | `main`, `guest`, `iot` | network it uses |
| `wire_type` | text | `wired`, `wireless`, `unknown` when offline | |
| `history_wire_type` | text, opt. | | last link type |
| `linked_device_info` | object, opt. | only when online | `device_id` of the unit, `connection_type[]`, `signal_level` {band: number 0 to 4}, `signal_strength` {band: number, dBm} |
| `client_mesh` | true or false, opt. | only when online | may the mesh steer it |
| `enable_priority` | true or false | | high priority |
| `remain_time` | number | seconds; -1 = always; counts down (DEV) | priority time left |
| `enable_isolation` | true or false | | isolated from the LAN |
| `link_priority` | object, opt. | | preferred unit and band |
| `space_id`, `owner_id`, `access_host` | text | | group, profile, LAN access |

- **RD-040** [READ-ONLY-SAFE · P1] The list includes devices that are offline. A blocked device appears as offline and carries no mark, so the blocked list is needed to tell the two apart (DEV).

`0x4014` returns `client_list_speed[]` with `mac`, `down_speed`, `up_speed` in KB/s. Clients without traffic may be missing.

### 3.8 Blocked, reserved and isolated devices

| Opcode | Fields |
|---|---|
| `0x4018` | `max_count` (128), `client_list[]` {`mac`, `name` b64, `client_type`}. Some firmware answers an empty object when nothing is blocked (UP) |
| `0x40C0` | `reservation_list_max_count` (64), `reservation_list[]` {`mac`, `ip`}. No names |
| `0x4302` | `enable`: the network-wide isolation switch |

### 3.9 LAN, DHCP and unit settings

| Opcode | Fields |
|---|---|
| `0x4211` | `lan_ip` {`ip`, `mask`}, `dns_server_ip[]`, `wan_ip[]`; other models may add `ipv6_lan_ip` {`ip`, `prefix`} |
| `0x4213` | `start_ip`, `end_ip`, `gateway`, `dns1`, `dns2` (text), `ip_amount_in_use` (number). No lease time |
| `0x423D` | `client_lease[]` {`mac`, `ip`}. No expiry time |
| `0x4092` | `enable`: DHCP helper for access point mode |
| `0x401A` | `enable`, `enable_night_mode`, `time_begin`, `time_end` (minutes, numbers here; an X60 sends text, UP). Newer firmware adds keys |
| `0x42E0` | `enable`, `setting` {`mode` `every_day` or `every_week`, `time` in minutes, `day` 0 = Monday, only for weekly} |

### 3.10 Port forwards, routes, helpers

| Opcode | Fields |
|---|---|
| `0x40B0` | `port_forwarding_list_max_count` (64), `port_forwarding_list[]` {`port_forwarding_id` text or number, `service_type`, `service_name` b64, `external_port`, `internal_ip`, `internal_port`, `protocol`}. Ports are text, `"80"` or `"80-90"` |
| `0x424A`, `0x421D` | `enable`. Newer firmware sends more keys for the SIP helper |
| `0x40D0` | `ddns_enable`, `ddns_info` {`mode` `tp_link`, `no_ip`, `dynamic`; `connection_status`; `domain_name`; `username` and `password` b64, **secret**}, `ap_changed` |
| `0x4294` | `max_count` (32), `interface[]`, `route_static_list[]` {`id`, `enable`, `name`, `ip`, `mask`, `gateway`, `interface`}. The name is plain text here and b64 on an X60 (UP) |
| `0x4298` | `route_system_list[]` {`ip`, `mask`, `gateway`, `interface` `internet` or `lan`}. Contains copies of the static routes (DEV) |

### 3.11 WAN port, VLAN, IPTV, MAC clone

| Opcode | Fields |
|---|---|
| `0x4242` | `type` `auto` or `fixed`, `fixed_wan_port` (-1 = none), `linked_port`, `port_list[]` {`port`, `is_iptv`, `ethernet_physical_speed`} |
| `0x420D` | `vlan` {`enable`, `iptv_enable`, `support_tag_802_1q`, `isp_name` b64, `iptv_mode`, `id`, `priority`, `iptv_id`, `iptv_priority`, `iptv_port`} |
| `0x4224` | `enable`, `type` `normal` or `bridge`, `vlan_id`, `vlan_priority` (text), `iptv_port` {`port_mode`, `ports[]` {`index`, `port`}, `uplink_port` {`device_id`, `port`}} |
| `0x4226` | `enable`, `clone_mode` opt., `mac` opt. |
| `0x4293` | `client_list[]` {`mac`, `name` b64, `client_type`} |

### 3.12 QoS, report, optimisation

`0x4219` returns `enable`, `has_set_bandwidth`, `upstream_bandwidth`, `downstream_bandwidth`, `upstream_bandwidth_max`, `downstream_bandwidth_max` in Kbps with **1024** per Mbps. `0x4222` returns `enable`.

`0x40E0` returns a list of months:

| Field | Type | Meaning |
|---|---|---|
| `year`, `month` | number | |
| `calculate_daily_flow.flow_count_list[]` | numbers | traffic per day, KB with 1024 steps (INF) |
| `calculate_daily_flow.total_flow` | number | traffic of the month |
| `calculate_daily_flow.client_flow_list[]` | `mac`, `name` b64, `flow` | traffic per client |
| `calculat_daily_clients.client_count_list[]` | numbers | clients per day. The misspelt key is the router's |
| `calculat_daily_clients.new_client_list[]` | `date`, `name` b64, `mac` | first seen |
| `network_optimization` | `scan_count`, `optimize_count` | |
| `parental_control`, `security` | objects | not used |

- **RD-050** [READ-ONLY-SAFE · P2] The number of months that a unit keeps is not known. The test unit returned two. Show what arrives and promise nothing.

`0x424F` (an action) returns `need_optimize`, `optimize_item.channel` (true or false), `optimize_time` (seconds) and sometimes `scan_time`.

### 3.13 Registered but not displayed

These answered with data on the test model. The software can save them for support or uses them as a snapshot, and no screen shows them. A second implementation can leave them out.

| Opcode | Contents |
|---|---|
| `0x4002` | features for the first set-up, hardware version, model |
| `0x400A` | placement of a unit: `support_plc`, `location`, `status` |
| `0x4010` | last vendor speed test: `down_speed`, `up_speed` (-1 = none), `last_speed_test_time`, `status` |
| `0x4028` | vendor messages. Not read, because reading may mark them as seen |
| `0x4029`, `0x4035`, `0x4039` | parental control: profiles, default filter levels, profile |
| `0x4036` | QoS mode: only an empty `custom_detail` list |
| `0x403B` | security: `db_update` {`checked_time` epoch seconds, `is_updating`}, `modules_status` with three values `enable` or `disable`, `protected_days` |
| `0x403D` | security history |
| `0x4050`, `0x4060`, `0x4070`, `0x4079`, `0x4080`, `0x408C` | IoT groups, owners, one-touch actions and their history, automations and their history |
| `0x40A0` | operating mode: `mode`, `modeList[]`, `fixed_wan_port` |
| `0x4239` | a list of named diagnostic counters, slow to read (3.5 s) |
| `0x4360`, `0x4361` | VPN server: WAN address, limits, servers. `0x4361` needs the body `{"type":"openvpn"}` |
| `0x4370`, `0x4372` | VPN client: `enable`, `kill_enable`, `client_access`, `server_setting`; list of servers |
| `0x4201`, `0x4202` | security categories and rules. Need the body `{"version":0}`; the reply held no names |

- **RD-060** [READ-ONLY-SAFE · P2] `0x4240` (remote management by a provider), `0x4061` and `0x4063` (copies of the MAC clone and VLAN reads) answered as well. The software refuses them, because the vendor app's table does not list them.

## 4. Reads that do not work on the test model

Numbers that are known only by name and that nothing uses are listed in [09b](09b-recorded-opcodes.md).

| Answer | Opcodes |
|---|---|
| Status 12, absent | `0x404E`, `0x4097`, `0x4098`, `0x409A`, `0x40E1`, `0x4101`, `0x4244`, `0x426A`, `0x427C`, `0x427E`, `0x428B`, `0x4295`, `0x42F3`, `0x42F7`, `0x4317`, `0x4318`, `0x4323`, `0x432B`, `0x4376`, `0x4378`, `0x437B`, `0x437F`, `0x4381`, `0x4383`, `0x4385`, `0x4390`, `0x4394`, `0x439B`, `0x43A0`, `0x43A6`, `0x43B0`, `0x43B5`, `0x43B9`, `0x43BE`, `0x43C4`, `0x43C7`, `0x43CA`, `0x43CC`, `0x43D0`, `0x43E0`, `0x43E2`, `0x4401`, `0x4403`, `0x4406` |
| Error code 1, rejected with an empty body | `0x402D`, `0x402F`, `0x4031`, `0x403A`, `0x4040`, `0x4049`, `0x404B`, `0x40A3`, `0x40F0`, `0x423A`, `0x423E`, `0x4261`, `0x4265`, `0x4267`, `0x4270`, `0x4276`, `0x4278`, `0x42B9`, `0x42BB`, `0x42EC`, `0x42EE`, `0x4330`, `0x4340`, `0x4342`, `0x4348`, `0x434B`, `0x434D`, `0x4350`, `0x4352`, `0x4357`, `0x4358`, `0x4359`, `0x435D`, `0x43AB` |

Some of them matter on other models:

| Opcode | Contents, where it exists |
|---|---|
| `0x427C` | router clock: `tz_region`, `time` in epoch seconds |
| `0x4295` | state and result of an optimisation scan, for firmware that scans in the background |
| `0x427E` | automatic firmware update |
| `0x404E` | provider profiles |
| `0x403A` | default websites of a filter; needs a body with a version, a start index and a version list |
| `0x40A3` | how the router detects a lost connection |

Not tried at all, but known from the vendor app (INF): `0x4327` state and speed of each Ethernet port, body `{"device_list":[{"device_id":"…"}]}`; `0x4321` negotiated speed; `0x407B` WAN information.

- **RD-070** [READ-ONLY-SAFE · P1] An implementation for another model SHOULD ask each read once, record whether it is answered, absent or rejected, and keep that result for the firmware version.
- **RD-071** [READ-ONLY-SAFE · P1] Never sweep unknown numbers. Try only numbers in this file, one after another with the normal spacing, and never those named in [WCT-162](09-write-catalogue.md#6-never-send-list).

## 5. Differences on other models

| Topic | Difference | Evidence |
|---|---|---|
| Whole number or text | numbers such as times and limits arrive as text on some models | UP (X60, BE85) |
| `0x4012` | more keys: `time_period`, `has_set_client_type`, `custom_client_type`, a limit on speed-limited clients | UP |
| Bands | tri-band units add keys such as `band5_2` and `band6` | UP |
| Route names | plain or b64 | DEV, UP |
| Empty lists | the list key may be missing | UP |
| `0x4006` | `wan_version` present and `lan` always present | UP |

- **RD-080** [READ-ONLY-SAFE · P1] Parsers MUST accept numbers written as text and the reverse for every number in this file, and MUST accept a missing list as an empty one. The original is stricter in places: it rejects a complete reply when a named field has an unexpected type (SW). A second implementation SHOULD drop only the field.
