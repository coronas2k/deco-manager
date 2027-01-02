# 09. Write catalogue

This file lists every change that the original software can send, may recognise, or refuses for ever. The rules that apply to all of them (tickets, snapshots, read-back, undo) are in the [write safety system](08-write-safety.md).

A read-only implementation MUST NOT send anything listed here. It needs only sections 5 and 6, to recognise numbers that must never leave the machine.

Evidence codes are explained in the [README](README.md#evidence-levels). "Model" in this file means the project's test device, an M4R v2 with firmware 1.8.2, unless another model is named.

## 1. Envelope and result codes

- **WCT-001** [WRITE · P1] A write body is a JSON object with two keys: `operation` (a word) and `params` (an object). Example: `{"operation":"set","params":{"enable":true}}`. The test model accepts this form (DEV). A body without it answers error code 1 on an upstream project's device (UP).
- **WCT-002** [WRITE · P2] The vendor app uses a different envelope: `config_version` (time in milliseconds) and `params`, without `operation` (INF). An implementation for another model must be ready for both. The opcode, not the word, selects the handler (UP).
- **WCT-003** [WRITE · P1] The words in use are:

| Word | Used with |
|---|---|
| `set` | every single-object setting, client settings, unit location |
| `add` | reservations, port forwards, static routes, IPv6 firewall rules |
| `edit` | changing an item in one of those lists |
| `delete` | removing a port forward only |
| `remove` | removing a route, a reservation, an IPv6 firewall rule or a client |
| `block`, `unblock` | the client block list |
| `reboot` | restarting units |

- **WCT-004** [WRITE · P1] `error_code` 0 means accepted. It does not mean applied. Any other value means refused, and the software reports the number together with a plain explanation when it knows one.

| Code | Meaning | Evidence |
|---|---|---|
| 1 | wrong envelope, wrong type or a missing key | UP |
| -2201 to -2211 | dynamic DNS problems. -2202: name taken. -2207: name contains a forbidden word | INF |
| -2301, -2309 | the external port is already in use | INF |
| -2302 | too many port forwards | INF |
| -2303 | service type not valid | INF |
| -2310 | the port belongs to the VPN server | INF |
| -2401 | the IP address is already reserved | INF |
| -2402, -2403, -2404, -2406 | the device needs a fixed address first | INF |
| -2405 | reservation conflict | INF |
| -3501 | QoS bandwidth has not been set | UP (X60) |
| -4201 | the LAN change conflicts with reservations | INF |
| -4202 | the LAN change conflicts with a VPN subnet | INF |
| -5301 | too many static routes | INF |
| -5302 | a route with the same network and mask exists | INF |
| -5401 to -5418 | VPN problems, single meanings unknown | INF |

## 2. Common rules

- **WCT-010** [WRITE · P1] **Copy, never invent.** When a body must contain values that the user did not change, those values come from a fresh read of the same object. A value that the router did not report is never made up, and the write is refused if the body needs it.
- **WCT-011** [WRITE · P1] **Smallest body that works.** Send only the part that the table below allows. A wider body can fail or reset other settings.
- **WCT-012** [WRITE · P1] **Whitelisted shape.** The write gate checks the complete body against the permitted shapes. An extra key, a missing key or a different type is refused before sending.
- **WCT-013** [WRITE · P1] **Compare before sending.** Every settings form carries a fingerprint of the values that it displayed. If the fresh read gives another fingerprint, the write is refused as out of date and the user reloads.
- **WCT-014** [WRITE · P2] **No empty change.** A change that equals the present value is refused, except in a supervised write-back test.
- **WCT-015** [WRITE · P1] **List changes.** Success of an add is: one more item, and an item with the wanted content. Success of a removal is: one item fewer, and the identifier or MAC is gone. Success of an edit is: the same count and the new content. All other items must be unchanged.
- **WCT-016** [WRITE · P1] The undo of a list removal is an add, and the item then gets a new identifier. The undo MUST NOT be checked by identifier.
- **WCT-017** [WRITE · P2] Text fields are Base64 of UTF-8 where the table says "b64". Lengths are checked before encoding.
- **WCT-018** [WRITE · P1] MAC addresses are written exactly as the router wrote them. A MAC that the router has never listed is written in upper case with hyphens.

### Guards for changes to one device

A panel that blocks or isolates the machine it runs on has locked its user out. These guards run before the gate accepts a job and again just before sending.

- **WCT-020** [WRITE · P1] The software MUST know which device made the request. It uses the address of the network connection, never a request header. Accepted answers: loopback, one of the host's own addresses, or an online client with that IP address (or with the MAC that the host's neighbour table gives for it). If the requester is unknown, nothing is blocked or changed.
- **WCT-021** [WRITE · P1] The host MUST have an address inside the router's LAN. Otherwise its own entry cannot be recognised, and the change is refused.
- **WCT-022** [WRITE · P1] The **block guard** refuses, in this order: an unknown requester; a device that the user marked as protected; the requester's own device; the panel host (any of its MACs or IPv4 addresses); a mesh unit (its MAC, either of its radio identifiers, or its IP); any device while the gateway address is unreadable; the gateway or an address upstream of the router.
- **WCT-023** [WRITE · P1] The **change guard** is the block guard without the "protected" test. It is used for removing a client.
- **WCT-024** [WRITE · P1] The **reservation guard** refuses edits and removals for the requester's device, the panel host, a mesh unit and the gateway. A new reservation for the requester's device or the panel host is accepted only at the address that the device has now.

## 3. Catalogue

Columns: **Grade** is the evidence for the body shape ("verified" = sent to the test model with the effect read back; "upstream" = verified on another model; "inferred" = never sent). **Cuts** says whether the change can interrupt connections. **Word** says whether the user types a confirmation word. **Undo** names what restores the old state.

### 3.1 Clients

| Change | Opcode | `params` | Snapshot reads | Grade | Cuts | Undo |
|---|---|---|---|---|---|---|
| Client settings | `0x4013` | `{client_list:[one entry]}`, see below | `0x4012` | per shape | per shape | per shape |
| Block | `0x4017` | `{client_list:[{mac, name, client_type}]}` | `0x4012`, `0x4018` | verified | that device | unblock |
| Unblock | `0x4019` | `{client_list:["<mac>"]}`, plain strings | `0x4018` | verified | no | block again with the listed name and type |
| Isolation switch | `0x4303` | `{enable}` | `0x4302`, `0x4012` | verified | isolated devices | off undoes on; off is not undone |
| Remove offline client | `0x4090` | `{client_list:[{mac}]}` | `0x4012`, `0x4018`, `0x40C0`, `0x4029` | inferred | no | none |

- **WCT-030** [WRITE · P1] Blocking copies the name and the type exactly as the client list gives them, and is refused if either is missing. It is also refused when the device is already blocked or the list is full (128 on the test model, DEV).
- **WCT-031** [WRITE · P1] A block is confirmed by the blocked list: one more entry, the same MAC, name and type. A blocked device stays in the client list as offline (DEV).
- **WCT-032** [WRITE · P1] `0x4013` accepts exactly one client per request and one of these shapes:

| Shape | Keys in the entry | Conditions | Grade | Undo |
|---|---|---|---|---|
| Rename | `mac`, `name` (b64), `user_set_name_type` = true, `client_type`, `enable_priority`, `remain_time`, `space_id` | the old name must still be there; never include `owner_id` | verified | the same body, `name` as before |
| Change type | as Rename, with another `client_type` and the same name | none | inferred on the test model; upstream (BE65) | the same body, `client_type` as before |
| Mesh steering for this client | `client_mesh`, `client_type`, `enable_priority`, `mac`, `name`, `owner_id`, `remain_time`, `space_id`, `user_set_name_type` = false | client online | verified | the same body, previous value |
| Isolation of this client | `enable_isolation`, `enable_priority`, `mac`, `remain_time`, `space_id`, `user_set_name_type` = false | see WCT-034 | verified | on is undone by off; off is not undone |
| Preferred unit and band | the whole entry as read, plus `link_priority` | see WCT-035 | two forms verified | none |
| High priority | `client_type`, `enable_priority`, `mac`, `remain_time`, `space_id`, `user_set_name_type` = false | see WCT-036 | one hour and off verified | the earlier state, with limits |

- **WCT-033** [WRITE · P1] `user_set_name_type` is a write-only flag. Without it a rename is acknowledged and ignored (DEV). The router presumably stops guessing a name for that device from then on (INF).
- **WCT-034** [WRITE · P1] The isolation flag of a client works only while the network-wide isolation switch is on. While the switch is off, the flag is accepted without effect (DEV). To isolate a device it must be online and must pass the block guard. The device leaves the LAN after about 7 seconds and keeps its internet access (DEV).
- **WCT-035** [WRITE · P2] `link_priority` contains `band_auto`, `device_auto`, plus `band` (a list with one of `band2_4`, `band5`) only when `band_auto` is false, plus `device_id` only when `device_auto` is false. Verified forms: both automatic, and a pin of the unit and band that the client uses at that moment. Other pins are inferred. A pin is strict: the client cannot join anywhere else (DEV), so the unit must be connected, the band must be on and the user types a word.
- **WCT-036** [WRITE · P2] Priority needs QoS switched on with rates set, and fewer prioritised clients than the router's maximum (16 on the test model). `remain_time` is in seconds: 3600 is verified, 7200, 14400 and -1 (always) are inferred. Off is `enable_priority` = false with `remain_time` = -1; it reads back as 0 (DEV). The read-back of a timed priority accepts any value from 1 to the requested number, because the router counts down. An undo can only restore one hour, whatever was left before.
- **WCT-037** [WRITE · P2] Rename, mesh, isolation and link changes are refused while the client has priority on or time remaining. Those bodies repeat the priority fields and could restart the timer.
- **WCT-038** [WRITE · P1] After any `0x4013` write, the fields that were not meant to change (name, type, priority, isolation, mesh, group and owner identifiers, interface, time remaining) are compared with the snapshot. A key that is missing in the first read-back is read again up to 3 times, 5 seconds apart.
- **WCT-039** [WRITE · P1] The isolation switch may be turned on only if every client reports its own isolation flag as false, checked again just before sending. Otherwise devices would be cut off that the user did not choose.
- **WCT-040** [WRITE · P2] Removing clients (`0x4090`) is for devices that are offline, not blocked and not reserved, and that pass the change guard. More than one device at a time needs the word. The software refuses this to users, because the shape is inferred. The vendor's name for this opcode looks like a read. It MUST NOT be probed.

### 3.2 Address reservations

| Change | Opcode | `params` | Grade | Undo |
|---|---|---|---|---|
| Add | `0x40C1` | `{reservation_list:[{mac, ip}]}` | verified | remove |
| Edit | `0x40C2` | `{original_mac, original_ip, mac, ip}`, not a list; the MAC does not change | verified | edit back |
| Remove | `0x40C3` | `{reservation_list:["<mac>"]}`, plain strings | verified | add |

All three use `0x40C0` as snapshot and read-back. They cut nothing. A device takes the new address when it renews its lease.

- **WCT-045** [WRITE · P1] A reserved address must be an IPv4 address inside the LAN and inside the DHCP pool. It must not be the network or broadcast address, an address of a mesh unit, the gateway or the router's LAN address, an address reserved for another device, an address in use by another online client, or an address leased to another device. If the pool or the lease list cannot be read, the change is refused.
- **WCT-046** [WRITE · P1] An add is refused if the device already has a reservation or the list is full (64 on the test model, DEV).

### 3.3 Wi-Fi

All wireless network settings use one opcode, `0x4008`. `params` is `{band2_4:{<part>}, band5_1:{<part>}}`, and `<part>` holds one of the keys `guest`, `host`, `iot`, never two.

- **WCT-050** [WRITE · P1] The body MUST contain only the named part. It never contains the `radio` or `backhaul` parts and never the whole wireless object. An upstream project found that the whole object fails with a type error while the guest network is on (UP, X60).
- **WCT-051** [WRITE · P1] The body is built from a fresh read, not from a cache. Every key that is sent must exist in that read, for each band that is sent. Only the values that were sent are verified.
- **WCT-052** [WRITE · P1] Any wireless write restarts the radios. Wi-Fi clients drop for 10 to 30 seconds (UP), including the device that shows the panel. The user is told before sending.

| Change | Keys | Conditions | Grade | Word |
|---|---|---|---|---|
| Guest on or off | `guest.enable`, same value on every non-separate band | turning on needs a stored name; skip bands whose `guest.is_separate` is true (UP, BE85) | verified | no |
| Guest name, password, security | `guest.ssid`, `guest.password`, `guest.encryption_mode`, both bands the same | open to WPA2 sends mode and password together; a password alone only when WPA2 is already on; open sends an empty password | verified | no |
| Guest time limit | `guest.access_duration`, a number of seconds: 3600, 14400, 86400, or -1 for no limit | reads back as text | verified | no |
| Guest access to the LAN | `guest.host_isolation` | the guest network must be disabled on 2.4 and 5 GHz | verified | no |
| Guest speed limit | `ssid`, `password`, `enable`, `encryption_mode`, `vlan_id` if the read has it, and `bandwidth_limit` with `enable`, `downstream_bandwidth`, `upstream_bandwidth` (all three values numeric, even when the read returns strings, UP BE85) | only while the guest network is off; 1 to 1000 Mbps; 1 Mbps = 1000 Kbps; both directions are needed to turn it on; -1 means not set | verified | no |
| IoT network | the whole `iot` object: `enable`, `ssid`, `password`, `encryption_mode`, `enable_wpa3`, `need_set_vlan`, `vlan_id` if the read has it | off on both bands, or on for 2.4 GHz alone; WPA2 only, no WPA3, no VLAN; password required; a name of its own; refused while the 5 GHz IoT network is on | verified | no |
| Main network name, password, security, hidden | all five `host` keys: `enable`, `ssid`, `password`, `encryption_mode`, `enable_hide_ssid`, both bands with the same text | only while both bands are on | name, password, hidden verified; security inferred | yes |
| Main 2.4 GHz band on or off | the five `host` keys of that band | never both bands off; not combined with a text change | verified | yes |

- **WCT-053** [WRITE · P1] The main 5 GHz band cannot be switched off. It may carry the wireless link between units.
- **WCT-054** [WRITE · P1] Limits: a network name is 1 to 32 bytes of UTF-8. A password is 8 to 63 printable ASCII characters. Both are sent as b64. The vendor app also knows a guest time limit of 0; its meaning is unclear, so it is not offered.
- **WCT-055** [WRITE · P1] After sending a wireless write the software waits 10 seconds before the first read-back.
- **WCT-056** [WRITE · P2] A password that the user types is registered with the log filter before anything else happens to it.
- **WCT-056a** [WRITE · P1] On tri-band models that report `guest.is_separate` = true on a band (observed on 6 GHz on a BE85, UP), that guest network is configured independently and may default to unconfigured OWE with no password. A multi-band guest toggle MUST skip bands where `guest.is_separate` is true, and MUST refuse if `guest.is_separate` is present with a non-boolean type.

| Change | Opcode | `params` | Snapshot reads | Grade | Cuts | Word | Undo |
|---|---|---|---|---|---|---|---|
| Fast roaming | `0x4209` | `{enable}` | `0x4208` | verified | Wi-Fi, briefly | no | none |
| Beamforming | `0x421C` | `{enable}` | `0x421B` | verified | Wi-Fi, briefly | no | none |
| MLO network | `0x43B1` | `{mlo:{...}}`, WCT-056b | `0x43B0`, `0x4009` | upstream (BE85) | MLO Wi-Fi | no | the old `mlo` object |
| ECO mode | `0x43C1` | whole object, WCT-057 | `0x43C0`, `0x43C2`, `0x4001`, `0x401A`, `0x4009` | off, and on all day: verified; schedule: inferred | 2.4 GHz, 15 to 30 s | yes | none |
| Wi-Fi schedule | `0x43C3` | five keys, WCT-058 | `0x43C2`, `0x43C0`, `0x4001`, `0x4009` | off: upstream (failed on BE85); rest inferred | all Wi-Fi during the window | yes | none |
| WPS | `0x4216` | `{wps_list:[one item]}`, WCT-059 | `0x4215`, `0x4012` | inferred, not enabled | no | yes | a join cannot be undone |

- **WCT-056b** [WRITE · P1] The MLO body MUST repeat every field of `mlo` from a fresh `0x43B0` read except `band_list` (including `password` when present, which MUST stay inside the transport layer and never enter logs, UI or disk records). Sending a partial `mlo` object (for example only `band`) is acknowledged with `error_code` 0 on a BE85 but silently disables MLO and clears `band` (UP, BE85). Wait 10 seconds before the first read-back.

- **WCT-057** [WRITE · P2] The ECO body is `enable`, `has_set_eco_mode` = true, `power_mode` {`type`, `schedule_mode`, `time_begin`, `time_end`} and `duration` as read. Only the type `low_power` is offered. `schedule_mode` is `all_day` or `custom`; times are whole minutes after midnight, 0 to 1439, begin and end different. Turning it off keeps `power_mode` as read. The read-back compares `enable` and the four `power_mode` values. It ignores `has_set_eco_mode`, and the counters in `duration`, which move by themselves (DEV).
- **WCT-058** [WRITE · P2] The Wi-Fi schedule body is `enable`, `time_begin`, `time_end`, `enable_band2_4` and `has_set_wifi_schedule` = true. While it is active all Wi-Fi is off, or only 5 GHz when `enable_band2_4` is true (INF). Conditions for turning it on: a cable connects the host with the main unit; the router's clock can be read; the window does not contain the present time and starts more than 60 minutes from now. The test model does not report its clock (`0x427C` is absent), so there the schedule can never be turned on. Any write sets the "has been set" flag to true, so it is not compared (DEV).
- **WCT-059** [WRITE · P3] A WPS item has `device_id`, `wps_state` (`scanning` or `idle`), `remaing_time` (the router's own spelling; always the read's `scanning_time`, also for a stop), `client_accessed` and `last_error_code` as read. One unit at a time, network names not hidden. It is never sent twice. Success is the state `scanning`, or `idle` with a device joined. For up to 2 minutes anybody in range can join the main network, so the software keeps this off.

### 3.4 Internet connection, IPv4

Opcode `0x4005`, `params` = `{wan:{…}}`. Snapshot reads `0x4004`, `0x400C`, `0x4006`, `0x4230`, `0x4211`. Word required. This is a watched write: the user must confirm that the connection works, or it is undone ([08](08-write-safety.md), section 9).

| Change | Keys inside `wan` | Grade |
|---|---|---|
| Ignore ping from the internet | `enable_ping` alone. True means that pings are ignored (DEV) | verified |
| Dynamic address settings | `dial_type`, `support_mtu_size` if the read has it, `mtu_size`, `enable_auto_dns`, and `ip_info` {`dns1`, `dns2`} only for manual DNS | inferred |
| PPPoE settings | as for a dynamic address | type and DNS verified, MTU inferred |
| Static address settings | `dial_type`, `support_mtu_size` if read, `mtu_size`, `ip_info` {`ip`, `mask`, `gateway`, `dns1`, `dns2` optional}; no `enable_auto_dns` | inferred |

- **WCT-065** [WRITE · P1] These are always refused: a change of connection type, a change of the PPPoE user name or password, and any body with `user_info`, `service_info`, `mac` or `lan`. This read does not return the PPPoE password, so such a change could not be undone.
- **WCT-066** [WRITE · P1] MTU is 576 to 1492 for PPPoE and 576 to 1500 for the other types.
- **WCT-067** [WRITE · P1] Static address rules: a mask from /1 to /30; address and gateway in the same subnet, different, neither being the network or broadcast address; not inside the LAN.
- **WCT-068** [WRITE · P1] A manual DNS server must not be `0.0.0.0`, `255.255.255.255`, a multicast or loopback address, or inside the LAN. Other private addresses are accepted.
- **WCT-069** [WRITE · P1] Every change except the ping switch dials the connection again. IPv6 over the same PPPoE session drops with it.
- **WCT-070** [WRITE · P2] The connection types `l2tp`, `pptp`, `dslite`, `v6_plus` and `ocn` are shown by name only and cannot be edited.

| Change | Opcode | `params` | Snapshot reads | Grade | Undo |
|---|---|---|---|---|---|
| MAC address clone | `0x4227` | `{enable:false}` or `{enable:true, clone_mode, mac}` | `0x4226`, `0x4004`, `0x400C` | inferred | needs mode and MAC in the snapshot if cloning was on |
| WAN port | `0x4243` | `{type:"auto"}` or `{type:"fixed", fixed_wan_port}` | `0x4242`, `0x4004`, `0x400C` | inferred | only if it was automatic, or fixed to the linked port |
| VLAN and IPTV off | `0x420E` | `{vlan:{enable:false, iptv_enable:false, support_tag_802_1q as read}}` | `0x420D`, `0x4224`, `0x4004`, `0x400C` | inferred | only if both were already off |

- **WCT-071** [WRITE · P3] `clone_mode` is `custom` or `connected_device`. The MAC is upper case with hyphens, not all zeros, not all ones, and its first byte is even. In the second mode the MAC must be in the list from `0x4293`.
- **WCT-072** [WRITE · P3] A fixed WAN port may only be the port that has the link now. Before a change to automatic, the user is warned that a backup connection may take over.
- **WCT-073** [WRITE · P3] VLAN can only be turned off. The port map must read back unchanged. If it is lost, the user has to set it again in the vendor app. All three changes in this table are refused to users, because their shapes are inferred.

### 3.5 Internet connection, IPv6

Opcode `0x4007`. Snapshot reads `0x4006`, `0x400C`, `0x4230`, `0x4004`, `0x4234`. Word required, watched.

- **WCT-075** [WRITE · P1] To switch off, send `{enable_ipv6:false}` and nothing else. To switch on, send `enable_ipv6` = true with `wan` and usually with `lan` {`assigned_type`}. `assigned_type` is one of `nd_proxy`, `slaac`, `dhcpv6`, `rdnss`.

| `wan.dial_type` | Other keys in `wan` |
|---|---|
| `dynamic_ipv6` | `get_addr_type` (`auto`, `stateful`, `stateless`, `non_address`), `enable_prefix_delegation`, `enable_auto_dns`, `ip_info` {`dns1`, `dns2`} when manual |
| `pppoev6` | the same, plus `enable_share_ipv4`; and `user_info` {`username`, `password`}, both b64, only when the IPv4 session is not shared |
| `6to4` | `enable_auto_dns`, `ip_info` when manual |
| `bridge` | none; `lan` is an empty object |

- **WCT-076** [WRITE · P1] If the read has no `wan_version`, or it is below 1, the change is two requests inside one job: first `enable_ipv6` with `wan`, then the complete body with `lan`. With `wan_version` 1 or higher the complete body is sent once. The test model needs two (DEV). A pure write-back of unchanged values is one complete body.
- **WCT-077** [WRITE · P1] Verified on the test model: off; and PPPoE with a shared session, automatic address, prefix delegation and automatic DNS, with `slaac` or `dhcpv6`. A user may accept another possible form as untested by typing the word. A combination that the vendor app cannot produce is always refused. The same acceptance is needed when the undo would send an untested form.
- **WCT-078** [WRITE · P1] When the connection uses an IPv6 PPPoE account of its own, a change that touches the account is refused, because the old account could not be restored. The user is told to turn IPv6 off first. When the account stays, only changed fields are sent. When the account is new, both fields are sent.
- **WCT-079** [WRITE · P1] Read-only keys are never sent back: `ip_info.ip`, `lan.ip`, `lan.prefix`, `wan_version`.
- **WCT-080** [WRITE · P1] The user is told before sending: turning IPv6 on can interrupt IPv4 (it happened twice on the test line, possibly caused by the provider, DEV); the bridge type exposes every device directly; a wrong login can make the provider lock the account.
- **WCT-081** [WRITE · P2] Changing the IPv6 type can erase the IPv6 firewall rules (UP). They are part of the snapshot, and the user is warned.

### 3.6 IPv6 firewall

| Change | Opcode | `params` | Grade |
|---|---|---|---|
| Add a rule | `0x4231` | `{firewall_list:[{ip, port, protocol, name}]}` | verified |
| Remove a rule | `0x4232` | `{firewall_list:[{id}]}` | verified |
| Change a rule | `0x4233` | `{firewall_list:[{id, ip, port, protocol, name}]}` | verified |

A rule opens one port on one address to the internet. All three need the word, use `0x4230` and `0x4006` as snapshot, and have no automatic undo, because the router chooses the identifiers.

- **WCT-085** [WRITE · P1] `ip` is a canonical IPv6 address, `port` a number from 1 to 65535, `protocol` one of `tcp`, `udp`, `all`, and `name` b64 of 1 to 32 characters (the limit is a guess, INF). The port reads back as text.
- **WCT-086** [WRITE · P1] Just before sending, a fresh `0x4006` must say that IPv6 is on and give a prefix. Reason: with IPv6 off, the router still accepts an add, but refuses changes and removals, so the rule would be stuck (UP). The prefix must be the one that the user saw.
- **WCT-087** [WRITE · P1] The address must lie in the router's /64 prefix. Refused addresses: the router's own (the bare prefix, interface identifier 1, the reported LAN and WAN addresses, and their interface identifiers on the prefix); the panel host together with the panel's own port; a duplicate (same address and port with the same or an overlapping protocol). The IPv6 addresses of satellite units appear in no read, so they cannot be refused.
- **WCT-088** [WRITE · P1] The list must equal what the user saw, must not be full (32 on the test model, DEV) and must contain the rule that is to be changed. The read-back compares all rules by content and ignores order and identifiers, because the router may renumber them.
- **WCT-089** [WRITE · P1] If the read-back fails, all further changes stop until the user clears the stop.

### 3.7 LAN and DHCP

| Change | Opcode | `params` | Snapshot reads | Grade | Word | Undo |
|---|---|---|---|---|---|---|
| DHCP pool and DNS | `0x4214` | `{start_ip, end_ip, dns1, dns2, gateway, ip_amount_in_use}` | `0x4213`, `0x4211`, `0x40C0`, `0x400F`, `0x423D` | DNS verified, pool inferred | yes | the old values |
| Router's LAN address | `0x4212` | `{lan_ip:{ip, mask}}` | `0x4211`, `0x4213`, `0x40C0`, `0x4004` | only an unchanged write-back was sent; a change is inferred | yes, watched | the old values |

- **WCT-095** [WRITE · P1] In the DHCP body `gateway` and `ip_amount_in_use` are sent as read. There is no lease time.
- **WCT-096** [WRITE · P1] Pool rules: both ends are canonical IPv4 addresses inside the LAN, neither being the network, broadcast or router address; the end is at least 20 above the start; the pool holds at least as many addresses as are in use, does not contain the router's address and keeps every reservation inside. The panel host and the mesh units must not move from inside the pool to outside or the other way round. Empty DNS means automatic. A second DNS server needs a first.
- **WCT-097** [WRITE · P1] LAN address rules: the mask is `255.255.255.0`, `255.255.252.0`, `255.255.0.0` or `255.0.0.0`; the whole network lies in one private block; it shares no address with the WAN side or with any other network the host is on; the interface that the host uses today already has a second address in the new range; reservations are readable and all stay inside.
- **WCT-098** [WRITE · P1] The LAN address read-back also checks that the DHCP pool and gateway lie in the new network. If they do not, the software undoes the change without waiting. Whether pool, reservations, forwards and routes follow a real change of address is unknown ([15](15-quirks-and-open-questions.md)).

### 3.8 Port forwarding and helpers

| Change | Opcode | `params` | Grade | Undo |
|---|---|---|---|---|
| Add a forward | `0x40B1` | the item, flat (not in a list) | verified | none; the user can delete it |
| Change a forward | `0x40B2` | the item as read, `port_forwarding_id` included, with the changed fields | verified | the item as read |
| Delete a forward | `0x40B3` | `{port_forwarding_id}` | verified | add the item without its identifier |
| UPnP | `0x424B` | `{enable}` | verified | the old value |
| SIP helper (ALG) | `0x421E` | `{enable}` | verified | the old value |
| Dynamic DNS off | `0x40D1` | `{ddns_status:false}` (the read calls it `ddns_enable`) | inferred, refused to users | none |

A new item has `service_type` = `custom`, `service_name` (b64), `external_port`, `internal_ip`, `internal_port` and `protocol` (`tcp`, `udp`, `all`). Ports are text: `"8443"` or `"9100-9120"`. An edit keeps the service type and any key that the software does not know. Snapshot reads: `0x40B0`, `0x424A`, `0x421D`, `0x40D0`. No word is needed and nothing is cut.

- **WCT-100** [WRITE · P1] Forward rules: a name of 1 to 32 characters without surrounding spaces; ports 1 to 65535 without leading zeros; ranges in rising order; an internal range as large as the external one, or empty for "the same"; a target inside the LAN that is not the network, broadcast, router, gateway or a mesh unit address, and not the panel host at the panel's own port.
- **WCT-101** [WRITE · P1] The external side must not include 67, 68, 546, 547, 20001 or 20002. Those serve address assignment and the router's own control service.
- **WCT-102** [WRITE · P1] An external range must not overlap another forward with the same protocol. `all` overlaps both. The list must not be full (64 on the test model; 16 is assumed when the router gives no maximum).
- **WCT-103** [WRITE · P2] A forward has no on/off key. It can only be deleted.
- **WCT-104** [WRITE · P1] Changes in this group, routes and DHCP can take effect late, from 6 seconds to almost 3 minutes after the acknowledgement (DEV). The read-back keeps looking for 180 seconds before it reports a failure.
- **WCT-105** [WRITE · P2] Dynamic DNS can only be switched off. Switching the vendor's own service on makes the router contact the vendor cloud, and other providers need stored credentials.

### 3.9 Static routes

| Change | Opcode | `params` | Grade | Undo |
|---|---|---|---|---|
| Add | `0x4299` | `{enable:true, name, ip, mask, gateway, interface:"lan"}` | verified | none; the user can remove it |
| Change | `0x4297` | the route as read, `id` included, with the changed fields | verified | the route as read |
| Remove | `0x4296` | `{route_static_id_list:["<id>"]}` | verified | add the route without its identifier |

Snapshot reads: `0x4294`, `0x4298`, `0x4211`, `0x4004`.

- **WCT-110** [WRITE · P1] The name is plain text on the test model (DEV) and b64 on an X60 (UP). It is compared both ways on the read-back.
- **WCT-111** [WRITE · P1] Route rules: a name of 1 to 32 characters; a contiguous mask of at least /8; a destination that is a network address and unicast; no overlap with the LAN or with a route that the router made itself (the default route and copies of static routes in `0x4298` are ignored); the destination must not contain a WAN address, WAN gateway or DNS server, and the change is refused if those cannot be read; no second route with the same network or name; at most 32 routes (test model, DEV).
- **WCT-112** [WRITE · P1] The gateway lies inside the LAN and is not the network or broadcast address, the router, a mesh unit or the panel host.
- **WCT-113** [WRITE · P1] A destination outside `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `100.64.0.0/10` and `169.254.0.0/16` takes traffic away from the internet connection. It needs the word.

### 3.10 Units

| Change | Opcode | `params` | Snapshot reads | Grade | Word | Undo |
|---|---|---|---|---|---|---|
| Location | `0x4003` | `{device_id, nickname}` | `0x400F` | verified | no | the old location |
| Restart | `0x4016` | `{device_list:[{device_id}]}` | `0x400F`, `0x4012`, `0x4004` | one satellite verified; more inferred | yes | none |
| Restart schedule | `0x42E1` | `{enable, setting:{mode, time, day}}` | `0x42E0` | write-back of an off schedule verified; the rest inferred | yes | none |
| Status light | `0x401B` | `{enable, enable_night_mode, time_begin, time_end}` | `0x401A` | see WCT-123 | no | the old values |

- **WCT-120** [WRITE · P2] `nickname` is one of the router's preset keys. Offered: `bedroom`, `hallway`, `kitchen`, `living_room`, `master_bedroom`, `office`, `study`, `basement`, `family_room`, `study_room`. The vendor app also knows `garden`, `garage`, `front_door` and `back_yard`, which older firmware may not accept (INF), so they are left out. Units with a name of the user's own are refused: an undo would have to send the custom form, which nobody has tested. The custom form is `nickname` = `custom` plus `custom_nickname` (b64) (INF).
- **WCT-121** [WRITE · P1] The main unit is never restarted: this ends the session, the internet and DHCP together, and gives the router a new host key (DEV). Every chosen unit must be connected. The change is never repeated: a satellite stays up for some time after the acknowledgement (about 45 s on an X60, UP).
- **WCT-122** [WRITE · P2] In the restart schedule `mode` is `every_day` or `every_week`, `time` is minutes after midnight and `day` is 0 for Monday to 6 for Sunday. `day` is sent always and compared only for a weekly schedule. A write-back of an unchanged value repeats the read exactly, without `day` if the read had none.
- **WCT-123** [WRITE · P2] The light has three modes: always on (`enable` true, night mode false), off at night (`enable` true, night mode true) and off (`enable` false). The body repeats the whole read. The test model only verified the change of `enable_night_mode`; on a BE85 turning `enable` off also requires `enable_night_mode` = false or the night-mode flag remains set (UP, BE85). Times are whole numbers on the test model and BE85, and text on an X60 (UP).

### 3.11 QoS, report and optimisation

| Change | Opcode | `params` | Snapshot reads | Grade | Word | Undo |
|---|---|---|---|---|---|---|
| QoS total bandwidth | `0x421A` | WCT-130 | `0x4219`, `0x4012` | verified for a rate change while QoS stays on; switching it is inferred | yes | WCT-132 |
| App / DPI QoS | `0x4379` | WCT-132a | `0x4378`, `0x4219` | upstream (BE85) | no | previous `dpi_qos_mode_info` / `enable` |
| Monthly report switch | `0x4223` | `{enable}` | `0x4222` | upstream (X60) | no | the old value |
| Network optimisation | `0x4250` | no body at all | `0x4009`, `0x400F` | verified | yes | none |

- **WCT-130** [WRITE · P1] The QoS body is `enable`, `has_set_bandwidth` = true, `bandwidth_mode` = `custom`, `upstream_bandwidth`, `downstream_bandwidth`, `upstream_bandwidth_max`, `downstream_bandwidth_max`. Rates are in Kbps with 1 Mbps = **1024** Kbps, from 1024 up to the maximum. The two maxima repeat the fresh read. The mode `speedtest` is never sent, because it relies on the vendor cloud (INF).
- **WCT-131** [WRITE · P1] A unit on which QoS was never set reports a rate of 100 and `has_set_bandwidth` = false. This means "not set". Turning QoS on with a rate below 1024 could limit the line to almost nothing, so it is refused.
- **WCT-132** [WRITE · P2] Any write sets `has_set_bandwidth` for good (UP, X60). An undo therefore compares the switch, and the two rates only if they were set before. If they were never set, the undo turns QoS off and leaves the new rates.
- **WCT-132a** [WRITE · P2] App / DPI QoS (`0x4379`) accepts two forms (UP, BE85): `{"enable": false}` disables DPI QoS and also switches `0x4219` QoS bandwidth off; `{"dpi_qos_mode_info": [...]}` selects or reorders priority modes and MUST echo every field of every entry from a fresh `0x4378` read, changing only `selected` and `priority`. When `0x4378` reports no `dpi_qos_mode_info` (for example while disabled as `{"enable": false}`), mode selection is refused.
- **WCT-133** [WRITE · P2] Whether switching the report off deletes earlier months is unknown. The user is told.
- **WCT-134** [WRITE · P1] Optimisation chooses new radio channels for the whole mesh. It needs a scan result (`0x424F`) not older than 10 minutes that recommends it, exactly one main unit, and all satellites connected and wired. An unchanged channel afterwards is a normal result. It is never sent twice and there is no way back to the old channel.

## 4. Changes that exist and are not offered

More numbers, known only by name, are in [09b](09b-recorded-opcodes.md). They are never sent.

| Opcode | Meaning | Why not |
|---|---|---|
| `0x4252` | 160 MHz channel width | the vendor app hides it on the test model |
| `0x42F1` | backhaul bandwidth | never verified |
| `0x4037` | QoS mode | the test model reports no current mode, so there is no undo |
| `0x403C`, `0x403E`, `0x403F` | antivirus modules, clear history, remove one entry | may make the router contact a third party; history cannot be restored |
| `0x4221` | delete the monthly report | cannot be undone |
| `0x423B`, `0x423C` | trusted websites | the read is rejected on the test model |
| `0x4268` | another antivirus module (UP) | its read is rejected on the test model |
| `0x4269` | optimisation schedule | its read is absent on the test model |
| `0x4362` to `0x4368` | VPN server and accounts | opens the home network to the internet; never verified |
| `0x4369`, `0x436A` | build and fetch the VPN client file | the file is a secret |
| `0x4371`, `0x4373` to `0x4375` | VPN client | can cut the internet; never verified |
| `0x40A4` | how the router detects a lost connection | not verified |
| `0x4011` | the router's own speed test | uses the vendor cloud |

- **WCT-140** [WRITE · P1] A write that is not in section 3 is refused, even if its number is known.

## 5. Guarded list

These changes are legitimate, but each can cut the internet or the LAN. A guarded opcode is refused unless a fixed, built-in list enables it. No setting can extend that list at run time.

| Enabled | Refused in every case |
|---|---|
| `0x4005` IPv4, `0x4007` IPv6, `0x4008` wireless, `0x4016` restart, `0x4212` LAN address, `0x4214` DHCP, `0x42E1` restart schedule | `0x404F` provider profile choice; `0x4058`, `0x4059`, `0x405A` connection profile add, change, delete; `0x407C`, `0x420C` WAN settings; `0x4093` DHCP in access point mode; `0x420E` VLAN; `0x4225` IPTV; `0x4227` MAC clone; `0x4243` WAN port; `0x42EB` mobile backup; `0x427F` automatic firmware update; `0x42D1` DSL; `0x43A7` combined port; `0x427D` system time; `0x4216` WPS; `0x43BA` captive portal |

- **WCT-150** [WRITE · P1] Section 3 describes bodies for `0x420E`, `0x4216`, `0x4227` and `0x4243`. The software builds and checks them, but the request port refuses them until the built-in list changes.
- **WCT-151** [READ-ONLY-SAFE · P1] A read-only implementation refuses every opcode in this section.

## 6. Never-send list

- **WCT-160** [READ-ONLY-SAFE · P1] The opcodes below MUST be refused in every mode, with no setting, tool or confirmation that allows them.

| Group | Opcodes | Reason |
|---|---|---|
| Firmware | `0x401D` install, `0x4205` download | can make a unit unusable |
| First-time setup | `0x400B`, `0x401F`, `0x4020`, `0x4021`, `0x4206`, `0x420B` | drives the set-up state machine |
| Standard mesh onboarding | `0x4332`, `0x4333`, `0x4335`, `0x4388` | joins or binds units |
| Leaving the network | `0x4022` remove a unit (resets it), `0x4023` unbind the network, `0x4217` remove the network | destroys the installation |
| Accounts and ownership | `0x4038`, `0x4218`, `0x4253` | can lock the owner out |
| Manager rights | `0x422A`, `0x4247`, `0x4248` | changes who can control the network |
| Operating mode | `0x40A1`, `0x40A2`, `0x43D2` | switches between router and access point and restarts the mesh |
| Mesh structure | `0x4091`, `0x420F` moves the main role, `0x42ED`, `0x438A`, `0x438B` | can split the mesh |
| Mesh internals | `0x4204`, `0x4238`, `0x40A9` | messages between units, not for clients |
| Certificates | `0x4511` | unit identity |
| Cloud functions | `0x428F` cloud status, `0x43EB`, `0x43ED` cloud backup, `0x422E` log collection | contact the vendor |
| Data updates | `0x4237`, `0x4291`, `0x434E` | download data |
| Third-party accounts | `0x4047`, `0x42F5`, `0x4282`, `0x4283` | change links to other services |

- **WCT-161** [READ-ONLY-SAFE · P1] Numbers outside `0x4000` to `0x7FFF` MUST be refused as business requests. Lower numbers are session control; `0x8000` and above are debug and factory functions (INF).
- **WCT-162** [READ-ONLY-SAFE · P1] Some harmless-looking numbers MUST NOT be probed either, because they act or reveal secrets: `0x4090` (removes clients), `0x4250` (starts optimisation without a body), `0x424F` (scan, uses radio time), `0x4028` (reading messages may mark them as read), `0x4207` (set-up), `0x4369` and `0x436A` (VPN client file), and the key, cloud and account reads `0x401C`, `0x401E`, `0x4228`, `0x4229`, `0x424E`, `0x4280`, `0x436D`, `0x436E`, `0x43BB`, `0x43C6`.
