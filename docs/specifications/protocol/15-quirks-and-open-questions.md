# 15. Incidents, device quirks, contradictions and open questions

This file collects what surprised the source project, where its documents and its code disagree, and what nobody knows. Nothing here is a requirement. The rules that follow from it are in the other files.

"Test model" means the one real installation of that project: two Deco M4R v2 units, US version, firmware 1.8.2 Build 20251027 Rel. 36869. Evidence codes are defined in the [README](README.md#evidence-levels).

## 1. Incidents on the real line

| What happened | What it taught | Evidence |
|---|---|---|
| Turning IPv6 on over PPPoE took the IPv4 connection down. It happened twice, on two days, and ended when IPv6 was switched off. The provider's side is the likely cause | IPv6 on is a watched change with an automatic undo to "off". The automatic undo never turns IPv6 on | DEV |
| A restart of a satellite: one gap of 114 s without ping replies, then one of 9 s. The unit list said "connected" nearly the whole time | Watch by ping as well, and wait at least 5 min | DEV |
| A Wi-Fi schedule write that changed nothing visible failed: the "was ever set" flag read back as true although false was sent | Never write that flag as false. Compare it separately | DEV |
| Isolation of one client was acknowledged and not applied, still wrong 4 min later | The flag works only while the general switch is on | DEV |
| The UPnP switch still showed the old value after more than 6 s and showed the new one within 3 min | Look again later before calling a write failed | DEV |
| Unplugging the internet cable: `link_status` stayed `plugged`. The cause and the IPv4 state changed step by step | Never use `link_status` alone. See section 5 of [10b](10b-diagnostics-and-history.md) | DEV |
| The SSH host key was different after a restart, with the same firmware | Accepting a new key must be possible, and is common | DEV |
| Blocking or renaming with an older form of the body was acknowledged and ignored | Success is what a read shows | DEV |
| The router port stayed open after writes on the test model, watched for about two and a half minutes | The waiting window comes from another model and is a precaution here | DEV |

## 2. Device quirks

### 2.1 Test model

- Unit locations and route names are plain text. Client names are Base64 (DEV).
- The feature list `0x4001` answers with a short list when asked without a body. The vendor's app asks with a role and a user name and then learns more. The source does not do this.
- With IPv6 off, `0x4006` leaves out how IPv6 was set up. `error_code` 1 in the IPv6 part of `0x400C` then only means "not configured".
- The list of static routes is mirrored in the list of system routes. Route identifiers look like two numbers with a hyphen.
- The restart schedule reply leaves out the weekday in daily mode.
- A client that renewed its lease can be listed with its former address for some time.
- `error_code` 1 is the usual answer for functions that the hardware lacks (cellular, USB, smart home hub, some security functions). Three reads gave 1 only because they need a body: the two security lists need a version number and the VPN server read needs a type.
- The security database has a date in 2020 while the firmware is from 2025. Whether the protection still works is unknown.
- Both NAT switches and routes may take from 6 s to almost 3 min to show a change.
- The reported attempt counter at login is not used by the source.

### 2.2 Other models, from upstream projects

- **X55:** the control port closed 5 to 14 s after a write and opened again 64 to 95 s after the write. After one restart it stayed closed for more than 45 min while the web interface worked (UP).
- **X60:** guest passwords and route names are Base64. The whole wireless write fails while the guest network is on if the body is too wide (UP).
- **BE85:** discovery may ask for the other SSH version line, and reports 8 allowed login attempts (UP).
- **Older units:** 512-bit RSA host keys and SHA-1 signatures were reported by an academic study (UP).
- Some firmware returns numbers as text, and some lists in several parts with a start index.

## 3. Documents and code of the source disagree

The specification follows the code in each row.

| Subject | Document or test title | Code |
|---|---|---|
| Guarded opcodes that are enabled | five | seven; `0x4016` and `0x42E1` came later |
| Second public address for the diagnosis | 9.9.9.9 | 8.8.8.8 |
| PPPoE layer | read again before calling it failed | one read |
| Echo not possible | fall back to a TCP connection | reported as unavailable |
| Discovery | a comment in the container files says broadcast | one datagram to one address |
| Address server writes | a note in the storage layout says never run | later records show verified runs |
| Two IPv6 options (neighbour proxy, DNS by router advertisement) | refused | allowed after the user accepts an untested shape |
| Isolation | one text says a client's flag works alone | the flag needs the general switch. A later test on the unit agrees with the code |
| Direction of the "ignore ping" flag | one upstream names it the other way round | follows the vendor app and the test model |
| License of one upstream project | permissive in one file, GPL in another | not applicable. Treat it as GPL: use no code from it |
| `0x420D` has two labels | the probing tool's own list gives it another label than the panel | the panel's decoder treats it as the VLAN read; so does [05](05-read-catalogue.md) |
| macOS | said to be impossible, because the checks supposedly do not reach the network | the address listing is general; what is missing is the neighbour table and the echo options (AUT) |

## 4. Weak points of the source worth avoiding

1. After "unreachable", screens do not recover by themselves (SES-091).
2. The offset of reply slices and the checksum of the body are not verified (FRM-013).
3. The error byte of the outer frame and several association messages are ignored without a note.
4. No reaction to sleep, resume or a changed network ([12b](12b-platform-differences.md)).
5. The product's own interface has no encryption and no browser security headers ([12](12-panel-platform.md)).
6. The router password is stored in clear in a settings file.
7. Clients in long-lived records are identified by an unsalted hash of the MAC address. The number of possible addresses is small enough to try them all, so this hides them from a casual reader only (AUT).
8. A stale value can hide the present state for up to 30 s in slow groups, for example in WPS.
9. A unit without a connection state counts as online on the overview and as not connected in the unit list.
10. The highest possible rate for QoS is 1024 Mbps on one screen, and the guest limit is 1000 on another.
11. Uptime classifies each sample alone, so it can disagree slightly with the outage list (DIA-094).

## 5. Open questions

"Matters for" says who should care: R for a read-only product, W for a product that writes.

### 5.1 Transport and session

| No. | Question | Matters for |
|---|---|---|
| Q-01 | Does any firmware check the software name in the SSH version line? The source copies the vendor app's name as a precaution. | R |
| Q-02 | Does the discovery request really open the SSH port, or is it always open? The source always sends discovery first. | R |
| Q-03 | How does a unit behave that asks for the other version line? Never tested by the project. | R |
| Q-04 | How long does the router keep the admin session after the client was killed or lost its network? | R |
| Q-05 | How many wrong passwords lock the router, for how long, and is the counter shared with the vendor's app? The waiting times are precautions. | R |
| Q-06 | Do goodbye reasons 3, 7 and 16 always mean that the vendor's app took over? | R |
| Q-07 | Does real firmware ever send compressed frames, or slices out of order? None was recorded. | R |
| Q-08 | Which size has the RSA host key of the test model? Which algorithms does it negotiate? Not recorded. | R |
| Q-09 | Does a restart of a satellite change the main unit's host key? The source assumes that it does not. | W |
| Q-10 | Is 400 ms the real minimum between requests, or only a value that worked? The app tries 100 ms since 2027-01-01 (`CLAUDE.md`, rule 3); the call log shows "asked twice" when a unit refused. **Seen on 2027-01-01:** a BE63 with firmware 1.3.5 answered 46 reads in a row with 100 ms between them; only `0x4265` was refused, as before with 400 ms. Shorter pauses and other models were not tried. The same log shows that a long reply is slow before its first part (8.1 s for 121 KB of clients) and not between the parts (14 parts in 17 ms). | R |
| Q-11 | Does reading client messages (`0x4028`) mark them as read? Never tried. | R |

### 5.2 Meaning of values

| No. | Question | Matters for |
|---|---|---|
| Q-20 | Unit of the traffic counters in the monthly report. Kilobytes are assumed. | R |
| Q-21 | How many months does the router keep? Two were seen. | R |
| Q-22 | A filled IPv6 client list (`0x4234`) was not seen on the test model. Its form comes from upstream. | R |
| Q-23 | IPv6 addresses of satellites are in no known read. | R |
| Q-24 | Why did the main 2.4 GHz switch read off and later on, with no schedule or energy saving active? | R |
| Q-25 | Do the link-speed reads `0x4321` and `0x4327` work on the test model? They were not tried. | R |
| Q-26 | Which code or name does each IPTV profile use, and how are names encoded? | R |
| Q-27 | Which name does the vendor's app show for a unit that has both a preset and an own name? The source had to choose. | R |
| Q-28 | Does the PPPoE gateway answer pings on lines other than the project's? Until it was seen answering, it is not blamed. | R |

### 5.3 Effects of changes

| No. | Question | Matters for |
|---|---|---|
| Q-40 | Do DHCP pool, reservations, forwards and routes follow a change of the router address? | W |
| Q-41 | Does an IPv6 type change erase the firewall rules on this model? Reported for others. | W |
| Q-42 | Does switching the monthly report off delete the old months? | W |
| Q-43 | What happens when an online client is removed, and do its block or reservation survive? | W |
| Q-44 | What happens when a MAC address is blocked that the router has never seen? | W |
| Q-45 | What does a guest duration of 0 mean on this model? | W |
| Q-46 | Do QoS rates limit the line? Downloads far above the configured total were measured. | W |
| Q-47 | The vendor's app does not let a manager account change QoS. Does the router enforce this? | W |
| Q-48 | Can a priority change alter a client's name? The user is asked to look. | W |
| Q-49 | Does the ping switch dial the connection again? Probably not. | W |
| Q-50 | Which duration does a restart reply contain? Its value was not recorded. | W |
| Q-51 | Do the security switches make the router contact its vendor? There are signs that they do. | W |
| Q-52 | Bodies for VPN, MAC clone, WAN port, VLAN and dynamic DNS come from the vendor's app or upstream. They were never sent. | W |
| Q-53 | Batch changes and schedules: single parts were tried with a person present. Long unattended use was not. | W |
| Q-54 | On a tri-band unit that reports a guest network on 6 GHz (seen on a BE63 with firmware 1.3.5), which band keys must the guest switch `0x4008` carry? **Upstream observation (BE85, UP):** the 6 GHz guest object carries `is_separate: true` and can default to unconfigured OWE with no password, so multi-band guest toggles must include only `band*` entries whose `guest` is an object with `is_separate` absent or `false` (WCT-056a). Still verify on BE63 whether `band6.guest` carries `is_separate` before toggling 6 GHz. | W |
| Q-55 | A BE63 with firmware 1.3.5 reports two keys more for its light than the catalogue lists: `led_individual_control` (false) and `schedule` (an empty list). WCT-123 says that the body repeats the whole read, the table lists four keys. The trial sends all six as read. **Answered on 2027-01-01:** the unit took them, off and on again, and only `enable_night_mode` changed. Whether four keys are enough was not tried. | W |

### 5.4 Platforms

| No. | Question | Matters for |
|---|---|---|
| Q-60 | Does the client work on macOS with a real router? Nobody tried. | R |
| Q-61 | Does the echo work in the project's own container host under its real security settings? | R |
| Q-62 | How should the software behave when the operating system refuses access to the local network? | R |
| Q-63 | What happens after hours of sleep, or on another network with the same address range? No code, no test. | R |

## 6. How to close a question

Record the model, firmware, date, the request in structure, the reply in structure without personal data, and what a second read showed. One observation on one model stays one observation: add it as evidence for that model only.

Questions with W need a person present, a cable connection, and a way back. Do not test them on a line that others depend on.
