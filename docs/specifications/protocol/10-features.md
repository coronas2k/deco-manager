# 10. Behaviour of each feature

This file says what each feature shows, what a user can do with it, and which rules decide that. It ties together the [reads](05-read-catalogue.md), the [derived values](06-normalisation.md) and the [changes](09-write-catalogue.md). Diagnosis, connection history and the speed test have their own file: [10b](10b-diagnostics-and-history.md).

For a read-only monitor, take every requirement tagged READ-ONLY-SAFE and skip the parts named "Changes".

## 1. Rules for every feature

- **FEA-001** [READ-ONLY-SAFE · P1] Every view that holds router data carries: the time of the read, whether it is stale, and whether a newer read is on the way. See NRM-090 for views made of several reads.
- **FEA-002** [READ-ONLY-SAFE · P1] Every value has three cases that MUST look different: a value, "the router does not report this", and "it could not be read now". Never show a missing switch as "off".
- **FEA-003** [READ-ONLY-SAFE · P1] A view fails only if its main read has no usable value, not even an old one. The failure says why (the session state) and, if known, when the next attempt is.
- **FEA-004** [WRITE · P1] Every setting carries "can be changed: yes or no" and the reason if not. The reason is known before the user tries. Reasons: the area is switched off, the shape was never tried on this model, the current state does not allow it, a guard applies.
- **FEA-005** [WRITE · P1] A request for a change has exactly one of these results:

| Result | Meaning | HTTP status in the original |
|---|---|---|
| accepted | a job exists; its number is returned | 202 |
| invalid | the input is wrong, or nothing would change | 400 |
| not found | the client, rule or unit does not exist | 404 |
| conflict | the state does not allow it: busy, guard, area off, stopped, read-only firmware | 409 |
| no data | a read needed for the decision failed | 503 |

- **FEA-006** [WRITE · P1] A change that would set the present value again is refused as "nothing to change" and is not sent.
- **FEA-007** [WRITE · P1] Before a change the software makes a fresh read of what it depends on and decides on that, not on what the screen showed. The gate reads again just before it sends ([08](08-write-safety.md)).

### 1.1 Feature map

| Feature | Main reads | Changes offered on the test model |
|---|---|---|
| Overview | `0x400C`, `0x400F`, `0x4012` | none |
| Clients | `0x4012`, `0x4014`, `0x400F` | rename, block, priority, isolation, roaming, preferred link |
| Block list, reservations, isolation | `0x4018`, `0x40C0`, `0x4302` | add, edit, remove |
| Units | `0x400F` | location, restart of a satellite |
| Status light | `0x401A` | always on or scheduled |
| Restart schedule | `0x42E0` | none, shown only |
| Wi-Fi, guest, IoT | `0x4009` | most fields |
| WPS | `0x4215` | none; built but not proven |
| Energy saving, Wi-Fi schedule | `0x43C0`, `0x43C2` | energy saving on or off |
| Fast roaming, beamforming | `0x4208`, `0x421B` | on or off |
| Internet IPv4 | `0x4004`, `0x400C` | DNS servers, static address values, reply to ping |
| Internet IPv6 | `0x4006`, `0x400C` | on or off, address assignment |
| IPv6 firewall | `0x4230`, `0x4234` | add, edit, remove a rule |
| LAN address, DHCP | `0x4211`, `0x4213`, `0x423D` | DNS servers that the router hands out |
| Port forwarding, routes | `0x40B0`, `0x4294` | add, edit, remove |
| UPnP, SIP helper | `0x424A`, `0x421D` | on or off |
| DDNS | `0x40D0` | none; switching off is built but not proven |
| WAN port, VLAN, MAC clone | `0x4242`, `0x4224`, `0x4061` | none, by decision |
| QoS | `0x4219` | bandwidth while QoS is on |
| Channel optimisation | `0x4009`, `0x424F` | scan, optimise |
| Monthly report | `0x40E0` | none; the switch is built but not proven |
| Schedules of the software itself | none | guest network and blocking at set times |

"Offered" is DEV for the one test unit. On another model the grade of each shape starts again (WSF evidence grades).

## 2. Overview

- **FEA-010** [READ-ONLY-SAFE · P1] The overview has three independent parts: internet, units, clients. Each loads, fails and ages on its own. Only when all three have nothing is the whole screen replaced by the "not available" view.
- **FEA-011** [READ-ONLY-SAFE · P1] It shows: the status line (NRM-053), total download and upload speed (NRM-045), a map from the internet through the main unit to the satellites, the connection type and WAN address, and the most active online clients with the total number.
- **FEA-012** [READ-ONLY-SAFE · P2] The WAN address is masked until the user asks to see it, because the overview is what people photograph and share. The mask returns when the screen is left.
- **FEA-013** [READ-ONLY-SAFE · P2] In the map each unit shows its name, whether it is the main unit, online or not, and its number of online clients. The number is left out while the client list has not arrived. The link to a satellite says "wired", the band, or nothing if unknown.
- **FEA-014** [READ-ONLY-SAFE · P2] The internet part has a named state for "unknown". It never falls back to "connected" when the router gives an unexpected word.

## 3. Clients

### 3.1 List

- **FEA-020** [READ-ONLY-SAFE · P1] The list has online and offline clients in two groups with counts. Each online client shows name, kind, IPv4 address, first IPv6 address if known, unit, link (band or wired), signal and speed.
- **FEA-021** [READ-ONLY-SAFE · P1] A client is linked to its unit by the unit's identifier. If the unit is not in the unit list, the client is still shown, without a unit name.
- **FEA-022** [READ-ONLY-SAFE · P2] Search looks in the name on the router, the user's own local name, IPv4 and IPv6 address, MAC address, unit name and maker. MAC and IPv6 input is brought to one form first, so any usual way of writing them matches.
- **FEA-023** [READ-ONLY-SAFE · P2] IPv6 addresses come from their own slow read (`0x4234`). It is made only after `0x4006` says that IPv6 is on, because it makes the router contact each neighbour (UP). While IPv6 is off, the answer is an empty list and "IPv6 is off". Addresses are grouped by MAC and duplicates are removed after bringing them to one form.

### 3.2 One client

- **FEA-024** [READ-ONLY-SAFE · P1] The detail view adds: all IPv6 addresses, MAC address with maker or "private address", signal in dBm, priority with time left, blocked or not, reserved address if any, isolation, roaming and preferred link where the router reports them, a diagnosis for wireless clients (10b), and the user's notes.
- **FEA-025** [READ-ONLY-SAFE · P2] A client that is not in the router's list gives "not found", not an empty page.
- **FEA-026** [READ-ONLY-SAFE · P2] The user's notes stay in the software. The router does not get them. Fields: own name up to 64 characters, note up to 1000, up to 10 labels of up to 24, and a "protected" mark. Saving with everything empty deletes the record. If the notes could not be read, do not offer the form: saving it would erase them.
- **FEA-027** [WRITE · P1] "Protected" means the software refuses to block, isolate or remove this client, by hand, in bulk or by schedule.

### 3.3 Changes to one client

The bodies are in WCT-030 and following. Here are the rules a user meets.

| Change | Allowed when | Extra step |
|---|---|---|
| Rename on the router | the old name can be sent back | none |
| Device kind | never tried, refused | none |
| Priority for 1 hour, or stop | QoS is on and has a bandwidth | none. Other durations are shown, marked as not tried |
| Keep out of roaming between units | online client | none |
| Preferred unit and band | only the pair the client uses now, or automatic | typed word for the pair, because the client cannot join elsewhere |
| Isolate from other clients | the isolation switch is on, the client is online and no guard applies | confirmation; a stronger warning if the kind is not a personal device |
| Block | no guard applies, list not full | confirmation |
| Remove an offline client | built, not proven, refused | confirmation; cannot be undone |

- **FEA-028** [WRITE · P1] Guards for block, isolate and remove: the client that asks, the computer that runs the software, every mesh unit, the gateway address and protected clients are refused. If the software cannot tell which client is asking, it refuses. The full rule is in [09](09-write-catalogue.md#guards-for-changes-to-one-device).
- **FEA-029** [WRITE · P2] After a priority change ask the user to check the name of the client. The change is sent with the name, and the project saw a doubtful case (DEV, unresolved).

### 3.4 Block list and reservations

- **FEA-030** [READ-ONLY-SAFE · P2] Both lists show the number of entries and the maximum the router reports, for example "3 of 64". They show the user's own name first, then the router's name, then "unknown device". MAC addresses are masked until the user shows them.
- **FEA-031** [READ-ONLY-SAFE · P2] A reservation also shows whether the client is online. A reservation for a client that the router no longer lists is kept in the view.
- **FEA-032** [WRITE · P1] A reservation needs an address that is inside the LAN, inside the DHCP pool, not the network, broadcast or router address, not reserved and not in use by another client. Entries that belong to a guarded device are shown locked. Bodies: section 3.2 of [09](09-write-catalogue.md#32-address-reservations).
- **FEA-033** [WRITE · P2] When the user picks a client for a new reservation, fill in its present address. A MAC address can also be typed.

### 3.5 Isolation

- **FEA-034** [READ-ONLY-SAFE · P2] Show the state of the general switch and the clients marked as isolated. A client's mark has an effect only while the switch is on (DEV).
- **FEA-035** [WRITE · P1] The switch can be turned on only while no client is marked and every listed client reports the flag. Reason: it was only tried in that state. Turning it on can be undone, but the software never reverses switching it off, because clients would lose contact with each other again without the user's wish. If marks exist while the switch is off, tell the user to clear them in the vendor's app.
- **FEA-036** [WRITE · P2] Removing all offline clients is a separate action with a typed word and a preview of the count. It keeps clients that are blocked, reserved or guarded. It is built but not proven, so it is refused.

### 3.6 Several clients at once

- **FEA-040** [WRITE · P2] Block, rename and reserve work for up to 10 clients in one batch. Each client appears once. The software, not the user interface, runs the batch, so closing the window does not stop it.
- **FEA-041** [WRITE · P1] A batch is a series of ordinary single changes with all their checks. Steps:
  1. Refuse if a batch is running, both before and after reading the client list.
  2. For each client in order: wait until the last change and its lockout are over; stop if the user asked to stop; stop if changes are not accepted at all; send; wait for the final result; store the state.
  3. Stop at the first failure.
- **FEA-042** [WRITE · P1] States of one item:

| State | Meaning |
|---|---|
| waiting | not yet its turn |
| sending | handed over, result open |
| done | confirmed by read-back |
| failed | refused for this client, or the change failed or was undone |
| not tried | the batch ended before it, or changes were not accepted at all |
| unknown | the software lost track or restarted while sending |

- **FEA-043** [WRITE · P1] After a restart the batch is finished: "sending" becomes unknown, "waiting" becomes not tried, and nothing more is sent.
- **FEA-044** [WRITE · P2] Clients that cannot take part are listed with the reason before the start: it is this device, already blocked, already reserved. For a rename only changed names are sent. Tell the user how long it takes: 25 to 95 seconds for each client, because each change waits out the router's lockout.
- **FEA-045** [WRITE · P3] The last finished batch stays visible until the user dismisses it, also after a restart. A running batch cannot be dismissed.

## 4. Units

- **FEA-050** [READ-ONLY-SAFE · P1] The list shows for each unit: name, main or satellite, model, firmware, address, MAC address, and online or not. The main unit is first.
- **FEA-051** [READ-ONLY-SAFE · P2] The unit view adds the link to the mesh and its clients. There is no temperature, load or uptime: no read gives them on the test model.
- **FEA-052** [WRITE · P2] The location can be changed only from one preset to another preset. A unit with an own name shows this name and cannot be changed, because the software could not send the old value back. Ten presets are offered. Four others that the vendor app knows (garden, garage, front door, back yard) were left out because they were never tried; a unit that has one of them is refused as well.
- **FEA-053** [WRITE · P1] Only a connected satellite can be restarted, with a typed word. The main unit and "all units" are refused: the software has no way yet to hold back other changes until the main unit is seen again. Such a restart also cuts the software's own session and gives the router a new host key (DEV).
- **FEA-054** [READ-ONLY-SAFE · P2] After a restart command the unit list keeps reporting the satellite as connected for most of the outage (112 s in one test, DEV). A host probe of its address shows the outage sooner.

### 4.1 Status light

- **FEA-055** [READ-ONLY-SAFE · P3] Three modes: always on, always off, off at set times. Rule: light disabled means always off; light enabled and night mode enabled means scheduled; else always on. The times are router time.
- **FEA-056** [WRITE · P3] The change sends all four fields as read and changes only the switches. Only the change between "always on" and "scheduled" was tried; the others are shown and refused. "Always off" leaves the stored night switch as it is.

### 4.2 Restart schedule of the router

- **FEA-057** [READ-ONLY-SAFE · P3] Show on or off, every day or a weekday, and the time in router time. The router leaves out the weekday in the daily mode.
- **FEA-058** [WRITE · P3] Saving needs a typed word because the whole network restarts. On the test model only the unchanged, disabled schedule was sent back, so a real change is refused.

## 5. Wi-Fi

### 5.1 Main, guest and IoT network

- **FEA-060** [READ-ONLY-SAFE · P1] Show for each network: name, on or off, security, hidden or not, the bands and their channels. Say when a value differs between the bands (NRM-080 to NRM-083).
- **FEA-061** [READ-ONLY-SAFE · P1] Never put a password into the view. Only say whether one exists. Showing it is a separate request that makes a fresh read and returns the three passwords (main, guest, IoT) once.
- **FEA-062** [READ-ONLY-SAFE · P2] The guest network also shows: whether guests can reach the local network (the inverse of `host_isolation`), the speed limit, and the time left. If the two bands disagree about local access, say so.
- **FEA-063** [READ-ONLY-SAFE · P2] If the reply lacks a part (guest, IoT, a band), show "not reported by this router" for this part.
- **FEA-064** [WRITE · P1] Changing the main network's name, password or visibility needs a typed word. Before it is sent, the user sees the new name and password and a join code, because every wireless device drops off, possibly also the one used for the change. An empty password field means "keep".
- **FEA-065** [WRITE · P2] The guest network can be switched, renamed and given a password and duration. Changing from open to protected needs a password. Local access and the speed limit need the guest network switched off first, and giving guests local access needs an extra confirmation. Fields that the user did not touch are not sent.
- **FEA-066** [WRITE · P2] The IoT network can be changed only while it is off. It can only be turned on for 2.4 GHz. A state with 5 GHz on, bands that differ, WPA3 or a VLAN is refused, because it was never tried.

### 5.2 WPS

- **FEA-067** [READ-ONLY-SAFE · P3] Show for each unit: waiting, open for a device with the seconds left, a device joined, or an error. The main unit is first.
- **FEA-068** [WRITE · P3] Start it on one unit at a time, with a typed word; the window is 120 seconds. It needs a visible network name. Not proven on the test model, so it is refused.

### 5.3 Energy saving and Wi-Fi schedule

- **FEA-070** [READ-ONLY-SAFE · P3] Energy saving: on or off, whole day or set times in router time. Wi-Fi schedule: on or off, the two times, and whether 2.4 GHz stays on.
- **FEA-071** [WRITE · P2] Energy saving can be switched when it is set to the low power mode for the whole day. With set times, turning it on is refused. Tell the user that 2.4 GHz drops for 15 to 30 seconds (DEV).
- **FEA-072** [WRITE · P2] The Wi-Fi schedule is shown but not changed on the test model. It can only be offered on after turning it **off** has been proven, since a user who is locked out needs that way back. The screen explains how to get back in: use a wired device, or wait for the end time.

### 5.4 Fast roaming and beamforming

- **FEA-073** [READ-ONLY-SAFE · P3] Two switches from `0x4208` and `0x421B`. If the read gives nothing, show "not reported" and not "off".
- **FEA-074** [WRITE · P3] Both can be switched without a typed word. Say that some old devices cannot connect while fast roaming is on.

## 6. Internet connection

### 6.1 IPv4

- **FEA-080** [READ-ONLY-SAFE · P1] Status part: online, offline or unknown; address, mask, gateway, both DNS servers, connection type, MTU. For PPPoE also the dial status. The account name is shown only on the settings screen. For the password, state only that one is stored.
- **FEA-081** [READ-ONLY-SAFE · P2] Say when IPv6 uses the IPv4 account, because a change of IPv4 then also drops IPv6.
- **FEA-082** [WRITE · P1] Can be changed: DNS servers (automatic or two addresses), the address values of a static connection. Shown only: connection type, account, password, MTU, provider service names. Reason for "shown only": a wrong value takes the network off the internet, and the undo would need the password.
- **FEA-083** [WRITE · P1] A connection change is a watched change: it is undone unless the user keeps it (section 9 of [08](08-write-safety.md#9-watched-writes-keep-or-undo)).
- **FEA-084** [READ-ONLY-SAFE · P2] "Answer pings from the internet" is read from `0x4004`. For the direction of this flag see the note in [05](05-read-catalogue.md#34-ipv4-connection-0x4004): two projects read it in opposite ways.
- **FEA-085** [WRITE · P2] Switching it needs a typed word.

### 6.2 IPv6

- **FEA-086** [READ-ONLY-SAFE · P1] Status part: on or off; type; internet state from `0x400C`; WAN address from `0x4006`, or from `0x400C` if missing; DNS servers. LAN part: prefix and the router's own link address. While IPv6 is off, show "off" and no old addresses.
- **FEA-087** [READ-ONLY-SAFE · P2] If the reply lacks a key or names an unknown type, show the status part, leave the settings part out, and say which key or value was the problem.
- **FEA-088** [WRITE · P1] While IPv6 is off, the router does not report how it was set up. The form is then filled from the newest stored snapshot in which IPv6 was on, never from a new read. Without one the user must choose a type. The view carries a version mark, and saving is refused if the router's settings changed since.
- **FEA-089** [WRITE · P1] Options that were never tried are marked. To send one the user ticks a box **and** types the word. Turning IPv6 on warns that IPv4 can drop too: in two tests the PPPoE session was cut (DEV, the provider is the likely cause).

### 6.3 IPv6 firewall

- **FEA-090** [READ-ONLY-SAFE · P2] Show each rule: target address, port or port text, protocol, name, and the number of rules with the maximum. A rule without an identifier cannot be addressed and is not listed. If the target belongs to a known client, show its name.
- **FEA-091** [WRITE · P2] Rules can be added and edited only while IPv6 is on and has a prefix. Removing needs only IPv6 on. The target must be a client address in the LAN prefix. Addresses of the router, of guarded devices and link-local addresses are not offered.
- **FEA-092** [WRITE · P3] Presets for common services fill in name, port and protocol. If the client list for choosing a target fails, typing an address still works. Only rules with one numeric port and a known protocol can be edited.

### 6.4 Shown only

- **FEA-093** [READ-ONLY-SAFE · P3] MAC clone: on or off, source, address, and the client it belongs to.
- **FEA-094** [READ-ONLY-SAFE · P3] WAN port: automatic or fixed, the port in use (the fixed port, else the linked one, else unknown), and for each port its link speed or "no link", its role (internet or local) and whether it is the TV port. The role is left out if the port in use is unknown. With a fixed port, say that the modem cable must be in this port.
- **FEA-095** [READ-ONLY-SAFE · P3] VLAN and TV: on if any of the three flags is true, unknown if none is true and one is missing, else off. Show VLAN number and priority of both networks. Hide a value of "0" while everything is off.
- **FEA-096** [WRITE · P3] The project decided not to offer changes for these three, because a wrong value cuts the internet and the shapes were not proven.

## 7. Local network

- **FEA-100** [READ-ONLY-SAFE · P2] DHCP view: pool start and end, gateway, DNS servers handed out, whether the router's automatic pool is on, and the devices with a lease (name, address, MAC masked, reserved or not). If a reserved address differs from the one in use, show both. There is no lease end time: the read has only MAC and address (DEV).
- **FEA-101** [READ-ONLY-SAFE · P2] LAN view: address, mask, and what depends on them: number of reservations, forwards, routes.
- **FEA-102** [WRITE · P1] Only the DNS servers of DHCP can be changed. The pool is shown only. The router's LAN address can be entered, but the change is refused as not proven. It is unknown whether the pool, reservations, forwards and routes would follow (open question).
- **FEA-103** [WRITE · P1] The check of a new pool or LAN needs all of: reservations, leases, unit addresses, this computer's addresses. If one of them could not be read, refuse. See sections 3.7 and 2 of [09](09-write-catalogue.md).
- **FEA-104** [READ-ONLY-SAFE · P2] Port forwarding: list with name, protocol, external port or range, internal address and port, on or off, and the maximum. Static routes: name, destination, mask, gateway, interface. The router's own routes are a separate list without changes.
- **FEA-105** [WRITE · P2] A route to a destination outside the private address ranges needs a typed word, because it can take part of the internet away. Rules in [09](09-write-catalogue.md#39-static-routes).
- **FEA-106** [READ-ONLY-SAFE · P3] UPnP and SIP helper: one switch each. DDNS: on or off, provider, domain, status.
- **FEA-107** [WRITE · P3] UPnP and the SIP helper can be switched. UPnP can take minutes to show in the read-back (DEV). DDNS can only be switched off, because setting it up needs an account with a provider; the off body was never sent, so it is refused.

## 8. QoS

- **FEA-110** [READ-ONLY-SAFE · P2] Show on or off, download and upload rate in Mbps, the maxima, and the clients with priority and their time left, with the maximum number of such clients. If no rate was ever set, show "not set" instead of the placeholder (NRM-064).
- **FEA-111** [WRITE · P2] The rate can be changed while QoS is on, from 1 to 1000 Mbps and not above the router's maxima, with a typed word. It is a watched change. The on/off switch itself is refused, because it was never tested.
- **FEA-112** [WRITE · P3] Warn when the new rate is less than half of the last measured speed. Say that the rate is not a hard limit: the project measured downloads above it (DEV).
- **FEA-113** [WRITE · P3] Fill in from a speed test: 90 % of the measured speed, rounded down, at least the minimum. Leave a direction as it is if it was not measured, is above the maximum, or is not more than 110 % of the present limit, since then the limit itself was probably measured. A test from the last 15 minutes is used again.

## 9. Channel optimisation

- **FEA-120** [READ-ONLY-SAFE · P2] Show for each band the channel in use and whether the configured value is automatic.
- **FEA-121** [WRITE · P1] The scan has a read opcode but makes the router act. Therefore: only on a direct request, one at a time, at least 2 minutes apart, never repeated by itself, never part of polling or snapshots.
- **FEA-122** [WRITE · P1] Record the attempt before sending. If it surely never left, take the record back and allow a new scan at once. If it was sent and there was no answer, hold every other change for 1 minute, because the router may still be scanning. A refusal by the router counts as an answer.
- **FEA-123** [READ-ONLY-SAFE · P2] Result states: no scan yet, running, improvement possible, none needed, scan too old. A result counts for 10 minutes.
- **FEA-124** [WRITE · P1] Optimise needs a fresh scan that recommends it, a typed word, and every satellite connected by wire. Wireless satellites were never tried and could lose the mesh. This is checked before the job and again by the gate. The procedure is in section 10.3 of [08](08-write-safety.md#103-channel-optimisation).
- **FEA-125** [WRITE · P2] The result shows the channel of each band before and after, says when all bands kept their channel, and lists other wireless values that changed.
- **FEA-126** [WRITE · P3] On firmware with the newer method, the scan answers only with a duration, and the result is polled from `0x4295` (UP). The test model does not have it.

## 10. Monthly report

- **FEA-130** [READ-ONLY-SAFE · P2] Read the report only when the user opens it or asks for new data. Never poll it, store it or write it to a log: it holds the names, addresses and habits of the household.
- **FEA-131** [READ-ONLY-SAFE · P2] For each month show: total traffic, traffic for each day, connected clients for each day, the ten clients with the most traffic, new clients with their first day, and the numbers of scans and optimisations. Leave out a part that the router does not give. The months are newest first and the newest is selected.
- **FEA-132** [READ-ONLY-SAFE · P3] Three separate cases: the report is empty (no months yet), recording is off, the state of recording is unknown (`0x4222` did not answer). In the last case do not show the switch.
- **FEA-133** [WRITE · P3] Switching recording off may erase the old months. Nobody tried it, so the change is refused. Clearing the report (`0x4221`) is not offered at all, because it cannot be undone.

## 11. Schedules of the software

The router cannot switch the guest network or block a client at a set time. The software does it with its own timer, using the ordinary changes.

- **FEA-140** [WRITE · P2] Actions: guest network on, guest network off, block one client, unblock one client. The list is closed: in live operation nothing else may run unattended.
- **FEA-141** [WRITE · P2] A schedule has an action, one to seven weekdays, a time to the minute, on or off, and for a client action the client. It keeps the time zone of the host at the time of saving. At most 20 schedules.
- **FEA-142** [WRITE · P2] The next run is computed from the wall clock in the stored zone. If the clock skips the time (start of summer time), run as soon as the clock has moved on. If the time occurs twice, run only the first time.
- **FEA-143** [WRITE · P1] The timer looks every 15 seconds. For each due schedule, in this order:
  1. Store a run, unique for schedule and due time. If it exists, do nothing.
  2. If the due time is more than 5 minutes ago, mark the run as missed and send nothing.
  3. Compute the next due time.
  4. Queue the run. Runs are executed one at a time.
- **FEA-144** [WRITE · P1] Executing a run: repeat the steps below, 30 seconds apart, until it ends or 5 minutes after the due time have passed. Measure these 5 minutes also with a clock that cannot be set back.
  1. End as skipped if the schedule was edited or switched off, or its area is off.
  2. Wait for the change in progress to end.
  3. Wait while the session cannot be used or changes are stopped. Make no read at all while the login is locked.
  4. Make fresh reads. An old value is not enough.
  5. If the wanted state is already there, end as "already so".
  6. Apply all guards again. Repeat the checks 1 and 3 directly before sending.
  7. Mark the run as sending, then send. From here on it is never sent again.
- **FEA-145** [WRITE · P2] When the session is "unreachable" (SES-091), first test the port with a bare connection without login. Only if it opens make one read, so that the session tries again.
- **FEA-146** [WRITE · P1] States of a run: pending, sending, done, already so, skipped, failed, missed, unknown. After a restart: pending becomes skipped; sending becomes done if its job is done, otherwise unknown. Nothing is sent again.
- **FEA-147** [WRITE · P2] After the third consecutive failure the schedule pauses. Keep that state and store the reason. "Done" and "already so" set the count to 0; other results leave it. An edit does not switch a paused schedule on again.
- **FEA-148** [WRITE · P1] Guest network on: refuse unless both bands use WPA2 and keep guests off the local network, and let the gate check this again on its own read. Guest network off is never undone automatically: undoing would turn a network on while nobody watches.
- **FEA-149** [WRITE · P1] Block: the guards of FEA-028 apply. The software also stores which client made the schedule (as a hash) and never blocks it. If this could not be determined, the user is told so. A client that is no longer in the router's list gives "skipped".
- **FEA-150** [WRITE · P2] Tell the user: the software must be running; late runs are not caught up; a missed "unblock" leaves the client blocked; switching a schedule off or deleting it does not undo what it did.
- **FEA-151** [WRITE · P2] Show for each schedule: next run, last run with result, why it is paused, and whether its area is on. The last 20 runs are listed. A stored schedule that cannot be understood is paused, shown as broken, and can only be deleted. Switching a schedule off always works; switching it on checks everything again.

## 12. Left out on purpose

The original does not offer these, although opcodes exist for some of them:

| Feature | Reason |
|---|---|
| Firmware update, factory reset, operation mode, changing the main unit, removing a unit, owner and manager accounts, onboarding | can make the router unusable or change who owns it; see the [never-send list](09-write-catalogue.md#6-never-send-list) |
| Cloud features: notifications, network name, backup, heat map, public IP and maker lookup, partner VPNs | need the vendor's cloud |
| Security (malicious site filter, intrusion prevention) | reads answer, changes were never tried; not shown |
| Parental controls | reads answer in part; listed as future work by the project |
| VPN server and client | reads answer; bodies known only from the vendor app; not built |
| Messages stored on the router (`0x4028`) | never read, since reading may mark them as read |

- **FEA-160** [READ-ONLY-SAFE · P3] Menu entries for features that are missing on purpose SHOULD say so and give the reason, instead of failing or being absent without a word.
