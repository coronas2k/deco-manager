# 06. Data normalisation and derived values

This file turns the raw replies of the [read catalogue](05-read-catalogue.md) into values that a person can read. All of it is safe for a read-only implementation.

## 1. Text

- **NRM-001** [READ-ONLY-SAFE · P1] Text that may be Base64 is decoded with these steps. The first step that fails returns the text as it was sent.
  1. The length is a multiple of 4 and the text uses only the standard Base64 alphabet with correct padding.
  2. The decoded bytes are valid UTF-8.
  3. The decoded text is not empty and has no control characters. Tab, line feed and carriage return are allowed.
- **NRM-002** [READ-ONLY-SAFE · P1] Reason for NRM-001: client names are Base64, but unit locations and route names on the test model are plain text (DEV). A short plain word with a length of 4, 8 or 12 can pass step 1 by chance. Steps 2 and 3 catch most of these cases, not all. A field that is known to be plain on the model SHOULD NOT be decoded.
- **NRM-003** [READ-ONLY-SAFE · P1] A client whose decoded name is empty is shown by its MAC address.
- **NRM-004** [READ-ONLY-SAFE · P1] The name of a unit:
  1. If the location is `custom` and an own name exists, decode the own name.
  2. Otherwise decode the location. If the result is only lower-case letters, digits and underscores and begins with a letter, replace the underscores with spaces and start each word with a capital: `living_room` becomes "Living Room".
  3. If nothing is left, use the unit's identifier.

  This applies wherever a unit is named. (The original skips step 1 in the client list, so a unit with an own name appears there as "Custom". SW, a defect.)

| Synthetic input | Result |
|---|---|
| `S2l0Y2hlbiBUVg==` | Kitchen TV |
| `office` as a location | Office |
| `master_bedroom` as a location | Master Bedroom |
| `QUJD` | ABC |
| `AAAA` | `AAAA` (decodes to control characters) |
| `my-tablet` | `my-tablet` (not Base64) |

## 2. MAC addresses

- **NRM-010** [READ-ONLY-SAFE · P1] To compare two MAC addresses, change both to lower case and remove every character that is not a letter or digit. Show and send the address as the router wrote it.
- **NRM-011** [READ-ONLY-SAFE · P2] MAC addresses that the user types are accepted with colons, hyphens, dots, spaces or no separators. The stored form is upper case with hyphens, for example `02-00-5E-10-00-01`.
- **NRM-012** [READ-ONLY-SAFE · P2] Maker lookup, offline only:
  1. If the second-lowest bit of the first byte is set, the address is locally administered. Say that it is a private (random) address and look no further.
  2. Otherwise look up the first 9, then 7, then 6 hexadecimal digits in the IEEE lists. The longest match wins.
  3. No match: show no maker.
- **NRM-013** [READ-ONLY-SAFE · P1] The lookup MUST NOT use an online service, because this would publish the household's devices.

## 3. IP addresses

- **NRM-020** [READ-ONLY-SAFE · P1] IPv6 addresses are compared and shown in the canonical form of RFC 5952. A trailing `/64` is removed first.
- **NRM-021** [READ-ONLY-SAFE · P3] A short form of an IPv6 address keeps the last two groups, because they tell devices apart. For an address on the LAN prefix show an ellipsis and these two groups. For another address put the first group in front.
- **NRM-022** [READ-ONLY-SAFE · P1] An empty address, and any address of an offline client, is shown as "none".

## 4. Units

- **NRM-030** [READ-ONLY-SAFE · P1] The unit with role `master` is the main unit; every other unit is a satellite. The main unit is listed first, the others stay in the router's order.
- **NRM-031** [READ-ONLY-SAFE · P1] A unit is online when `group_status` is `connected`. When the key is missing, the original's overview says online and its unit screen says offline (SW). A second implementation MUST choose one rule for all screens. "Unknown" is the honest value (AUT).
- **NRM-032** [READ-ONLY-SAFE · P1] The link of a satellite to the mesh, first match wins:

| `connection_type` contains | Link | Band |
|---|---|---|
| `wired` | wired | the band is still reported when a wireless link exists as well |
| `band5` | wireless | 5 GHz |
| `band2_4` | wireless | 2.4 GHz |
| anything else | unknown | none |

- **NRM-033** [READ-ONLY-SAFE · P1] Signal strength is given only for a wireless link, from the key of the band in use. The main unit has no link at all.
- **NRM-034** [READ-ONLY-SAFE · P1] The number of clients of a unit is the number of **online** clients whose link names that unit. Clients without a unit are counted in the total only.

## 5. Clients

- **NRM-040** [READ-ONLY-SAFE · P1] A client is online only if `online` is true. A missing key means offline.
- **NRM-041** [READ-ONLY-SAFE · P1] For an offline client do not show address, unit, band, signal or speed, even when old values are in the reply.
- **NRM-042** [READ-ONLY-SAFE · P1] The link of a client, first match wins: `band5`, `band2_4`, `wired` in its connection list, or `wire_type` = `wired`. Otherwise unknown. Unlike for units, wireless is checked before wired.
- **NRM-043** [READ-ONLY-SAFE · P1] Device kinds for display:

| Router value (any letter case) | Kind |
|---|---|
| `phone`, `tablet`, `tv`, `printer`, `camera` | the same |
| `pc`, `computer`, `laptop` | computer |
| `iot_device`, `iot` | smart device |
| `entertainment`, `game` | entertainment |
| anything else or missing | other |

- **NRM-044** [READ-ONLY-SAFE · P1] Speeds are joined by MAC. If the speed read was answered but has no entry for an online client, its speed is 0. If the read failed, the speed is unknown. The two MUST look different.
- **NRM-045** [READ-ONLY-SAFE · P1] The total speed is the sum over online clients. If the speed read failed, the total is unknown, not 0.
- **NRM-046** [READ-ONLY-SAFE · P2] Signal bars: 0 none, 1 weak, 2 medium, 3 or 4 strong. Always give the word or the dBm value as well as the picture.
- **NRM-047** [READ-ONLY-SAFE · P2] Priority: off when the flag is false or 0 seconds are left; "always" for -1 or a missing time; otherwise the remaining minutes, rounded up.
- **NRM-048** [READ-ONLY-SAFE · P2] "This device": compare the address of the viewer's connection with the online clients, by IP address or by the MAC in the host's neighbour table. The second way is needed because the router can keep an old address after a lease change (DEV).

## 6. Internet status

- **NRM-050** [READ-ONLY-SAFE · P1] Internet state is `online` or `offline` only when the router says exactly that. Any other value or a missing key is "unknown".
- **NRM-051** [READ-ONLY-SAFE · P1] The cable is plugged when `link_status` is `plugged`, unplugged for any other value and unknown when the key is missing.
- **NRM-052** [READ-ONLY-SAFE · P1] WAN address and connection type come from `0x4004`. If this read is not available, take them from `0x400C`.
- **NRM-053** [READ-ONLY-SAFE · P2] One status line summarises the network. First match wins:

| # | Condition | Message to convey | Level |
|---|---|---|---|
| 1 | internet offline | the internet is down | danger |
| 2 | any unit offline | which unit is offline (the first) | warning |
| 3 | internet unknown | the internet state is not known | warning |
| 4 | internet online and all units online | all is well | good |
| 5 | one of the two parts has not arrived | nothing yet; never "all is well" from half of the data | pending |

- **NRM-054** [READ-ONLY-SAFE · P2] Connection types have readable names: PPPoE, dynamic address (`dhcp`, `dynamic_ip`), static address (`static`, `static_ip`), L2TP, PPTP. Show any other value as the router sent it, and "not available" when missing.

## 7. Units of measurement

- **NRM-060** [READ-ONLY-SAFE · P1] The router does not use one unit for speed:

| Value | Unit of the raw number | Conversion |
|---|---|---|
| Client and unit speeds (`0x4014`, `0x422F`) | KB/s | see NRM-061 |
| QoS bandwidth (`0x4219`) | Kbps | 1 Mbps = **1024** Kbps |
| Guest speed limit (`0x4009`) | Kbps | 1 Mbps = **1000** Kbps |
| Monthly traffic (`0x40E0`) | KB | steps of 1024 (INF, not compared with a real download) |
| Signal strength | dBm | none |

- **NRM-061** [READ-ONLY-SAFE · P1] Speeds below 1000 are shown as whole KB/s. From 1000 they are divided by 1024 and shown as MB/s with one decimal. Both zero is shown as idle. (An implementation that follows the vendor app's own rounding instead is equally valid. The raw unit is what matters.)
- **NRM-062** [READ-ONLY-SAFE · P2] Traffic: below 1024 KB as whole KB; below 1024² KB as MB with one decimal; above as GB with two decimals.
- **NRM-063** [READ-ONLY-SAFE · P2] QoS rates are shown in Mbps, rounded to two decimals.
- **NRM-064** [READ-ONLY-SAFE · P1] Special values:

| Value | Where | Meaning |
|---|---|---|
| -1 | `remain_time` of a client | priority without a time limit |
| `"-1"` | guest `access_duration` | no time limit |
| -1 | guest speed limit | not set |
| 100 with `has_set_bandwidth` = false | QoS rates | not set; not 100 Kbps and not 100 Mbps |
| `"0"` | `radio.channel` | automatic |
| -1 | `fixed_wan_port` | no fixed port |
| -1 | vendor speed test | never run |

- **NRM-065** [READ-ONLY-SAFE · P2] Measured speeds (Mbps) and latencies (ms) are shown whole from 100 and with one decimal below 100. An availability percentage is cut to two decimals and never rounded up to 100. Packet loss has one decimal below 10 percent.

## 8. Time

- **NRM-070** [READ-ONLY-SAFE · P1] Times that the software records are UTC. They are shown in the viewer's time zone with a 24 hour clock, and with a date order that cannot be misread (day, month name, year).
- **NRM-071** [READ-ONLY-SAFE · P1] The router stores a time of day as a count of minutes since 00:00, in **its own** time zone. Show them as a clock time and never convert them to the viewer's zone. The test model does not report its zone.
- **NRM-072** [READ-ONLY-SAFE · P1] Weekdays are 0 = Monday to 6 = Sunday. Many date libraries start with Sunday.
- **NRM-073** [READ-ONLY-SAFE · P3] In the monthly report the first daily value is day 1 (INF). Dates arrive as year-month-day without leading zeros. A date in another form is shown as sent.
- **NRM-074** [READ-ONLY-SAFE · P3] Durations: seconds below one minute, minutes below one hour, hours and minutes below one day, then days and hours.

## 9. Wireless

- **NRM-080** [READ-ONLY-SAFE · P1] The router keeps separate values for each band, but most screens show one network. Main network: take the values of 5 GHz, or of 2.4 GHz if 5 GHz is missing, and say so when the bands differ.
- **NRM-081** [READ-ONLY-SAFE · P1] The guest network is on when it is on in both bands and off when it is off in both. Any other state is shown as "differs between the bands".
- **NRM-082** [READ-ONLY-SAFE · P2] The IoT network is on when it is on in any band. Its normal state is 2.4 GHz only.
- **NRM-083** [READ-ONLY-SAFE · P2] The channel in use is `backhaul.channel`; `radio.channel` is only the configured value. A band whose main network is off is marked as off.
- **NRM-084** [READ-ONLY-SAFE · P1] Passwords are never part of a general view. A password is fetched with its own fresh read when the user asks to see it, shown, and forgotten.
- **NRM-085** [READ-ONLY-SAFE · P3] A join code for phones uses the common text form `WIFI:T:<WPA or nopass>;S:<name>;P:<password>;H:<true or false>;;`. The characters `\ ; , : "` in name and password get a backslash in front.

## 10. Combining reads

- **NRM-090** [READ-ONLY-SAFE · P1] A view made of several reads carries the **oldest** read time. It is stale if any part is stale. It is refreshing only if every stale part is being refreshed.
- **NRM-091** [READ-ONLY-SAFE · P1] Each view knows which reads it needs and which are optional. If a needed read is not available, the view is not available. If an optional read is missing, only its values are unknown.

| View | Needed | Optional |
|---|---|---|
| Overview, internet part | `0x400C` | `0x4004` |
| Overview, units | `0x400F` | `0x422F`, `0x4012` |
| Clients | `0x4012`, `0x400F` | `0x4014` |
| IPv6 addresses of clients | `0x4006`, then `0x4234` while IPv6 is on | none |
| Reservations | `0x40C0` | `0x4012` for names |
| Report | `0x40E0` | `0x4222` |

- **NRM-092** [READ-ONLY-SAFE · P2] Lists that the router returns without names (reservations, leases, speeds) are joined with the client list by MAC. Reservations of devices that the client list does not know are still shown, by MAC.

## 11. Order

- **NRM-100** [READ-ONLY-SAFE · P2] Months: newest first. Clients in the report: most traffic first, at most ten. Clients on the overview: online only, highest total speed first, at most 5 on a small screen and 8 on a wide one. WPS states: main unit first.
- **NRM-101** [READ-ONLY-SAFE · P3] A list sorted by speed is sorted again at each poll, so rows can move under the pointer (SW). The default order is therefore by name, and names are the tie-breaker. A second implementation MAY hold the order while the user is selecting (AUT). The client list is described in [13](13-client-behaviour.md).
