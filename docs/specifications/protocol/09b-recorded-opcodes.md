# 09b. Recorded opcodes that nothing uses

The source also keeps the vendor app's complete table of opcodes: 577 numbers. It uses the table for one rule: a number that is not in it is never sent. [05](05-read-catalogue.md) and [09](09-write-catalogue.md) describe the numbers that the software uses, tried or blocks. This file lists the rest, so that you recognise a number and do not mistake it for a safe one.

- **WCT-170** [READ-ONLY-SAFE · P1] No opcode in this file may be sent. Most were never sent by the source, and nothing is known about their effect on the test model.
- **WCT-171** [READ-ONLY-SAFE · P2] Refuse any number that is in no catalogue, even if it lies in the business range.

All numbers and meanings here are evidence class UP: they come from the vendor app's table as published by an upstream project. The short names are this specification's own. "Read" and "change" follow from the name in that table, not from a test (INF). A number marked with * is missing from the table and was seen in the app only.

## 1. Clock, vendor speed test, units

| Reads | Changes |
|---|---|
| `0x400D` bridge state; `0x400E` system time; `0x4024` speed test history; `0x4026` latest speed test; `0x431A` load of units | `0x4025` clear the speed test history; `0x4027` stop a speed test; `0x40A6` name several units |
| `0x4235` state of a firmware transfer between units; `0x4301` latest firmware list | `0x40AA` replace a unit |
| `0x40A5`, `0x40A7`, `0x40A8` simplified set-up: network data, result, devices found | |
| `0x420A` units found in set-up; `0x4331`, `0x4334` standard mesh controller and result in set-up; `0x4389` standard mesh state; `0x438C` its pairing state | `0x438D` stop its pairing |
| `0x4246` rights of managers | |
| `0x40AB`* wired set-up of units: state | `0x40AC`* the same: switch, body `{enable}`; `0x40AD`* the same: supported units |

## 2. Parental control

The first generation. It should work on the test model (INF: its screens exist in the app), but the test installation has no profiles.

| Opcode | Meaning | Parameters recorded from the app |
|---|---|---|
| `0x402A` | add a profile | `owner_list`: items with `bed_time`, `time_limits`, `workday`, `weekend`, `filter_level`, `client_list` |
| `0x402B` | delete profiles | `owner_list`: identifiers |
| `0x402C` | change a profile | `owner_id` and the changed parts, such as `name`, `filter_level`, `filter_level_detail`, `bed_time`, `time_limits`, `workday`, `weekend` |
| `0x402E` | pause the internet for a profile | `owner_id`, `internet_blocked` |
| `0x4030`, `0x4236` | block and unblock a website | `owner_id`, `website` |
| `0x4032` | read the filter categories | |
| `0x4033`, `0x4034` | add and remove a client | `owner_id`, `client_list` |
| `0x4220` | clear the history | `owner_list`: identifiers |

The three reads of a profile (`0x402D`, `0x402F`, `0x4031`) take `{owner_id}`. `workday` and `weekend` are bit sets of days, 31 and 96 by default. Bed times are minutes after midnight.

Later generations of the same function: `0x40E2` to `0x40EF` (profiles, insight, allowed sites, app blocking and limits, history, bonus time), `0x40F6`, `0x428C`, `0x428D`, `0x429D`, `0x429F` (app limits), `0x4271` to `0x4275`, `0x4277`, `0x4279`, `0x427A`, `0x427B` (another provider's profiles, family time and allowed sites).

## 3. Clients and access

| Reads | Changes |
|---|---|
| `0x40F2` traffic use, with `period_mode`, `start_date`, `end_date`, `start_index`, `amount`; `0x40F3` its switch; `0x40F5`, `0x40F7` traffic of one client by app and by category | `0x40F4` the switch, body `{enable}` |
| `0x43F0` fixed pairs of IP and MAC address | `0x43F1` switch; `0x43F2` add; `0x43F3` remove; `0x43F4` change |
| `0x43F6` wake-up list | `0x43F7` add; `0x43F8` remove; `0x43F9` send a wake-up packet |
| (its reads are in [05](05-read-catalogue.md)) | network access control: `0x4402` mode; `0x4404` add to and `0x4405` remove from the allowed list; `0x4407` apply |

## 4. Wireless

| Reads | Changes |
|---|---|
| `0x422B` names of networks nearby; `0x422D` main network in another mode | `0x422C` the same |
| `0x42F2` result of a channel width change | |
| `0x4310` reserved backhaul | `0x4311` the same |
| `0x4392` puncturing of wide channels | `0x4393` the same |
| `0x43FB` congestion relief | `0x43FC` the same |
| `0x43CD`, `0x43CE`, `0x43CF` advanced energy saving: power now, list of games, expected quiet time | `0x43C8` skip once; `0x43CB` settings |
| | `0x4319` backhaul optimisation; `0x4377`, `0x4387` coordinated 6 GHz power; `0x4391` channel limits; `0x43A1` smart antenna; `0x43B1` multi-link network; `0x43B6` multi-user mode |
| Coverage map and adaptive Wi-Fi: `0x4410`*, `0x4411`*, `0x4412`*, `0x4413`*, `0x4414`*, `0x4415`*, `0x4421`*, `0x4422`*, `0x4423`*, `0x4424`* (which are reads is not recorded) | |

## 5. Internet, ports, local network

| Reads | Changes |
|---|---|
| `0x4057` connection profiles | |
| `0x405B`, `0x405D` address translation for TV: state, profiles | `0x405C` state; `0x405E` add; `0x405F` change; `0x4069` delete |
| `0x406B`, `0x406D` connection for telephony: state, profiles | `0x406C` state; `0x406E` add; `0x406F` change; `0x4072` delete |
| `0x4328` exposed host | `0x4329` the same |
| `0x43E5` result of a hotspot test | `0x43D1` encrypted name service; `0x43D3` test of its server |
| `0x4292`, `0x42A0`, `0x42D2` DSL: state, settings, connection | `0x42A1` settings |
| `0x42EA` mobile backup | `0x4102` combine two ports; `0x4322` port speed; `0x42F4` firewall protection |
| `0x424C` powerline pairing | `0x424D` start it |
| `0x43EA` backup file of the configuration (contains secrets); `0x43EC` its schedule | |
| | `0x4379`, `0x437A` QoS by application; `0x436B` new keys for the second VPN type |

## 6. Security

| Reads | Changes |
|---|---|
| | `0x4262` protection modules of the second provider; `0x4263` start a scan, with `scan_type` as a list of `network_security`, `network_quality` or `client_security`; `0x4264` stop it; `0x4266` optimise after it |
| | `0x4324`, `0x4325`, `0x437C`, `0x437D` add to and remove from lists of allowed websites; `0x43BF` camera protection; `0x4386` consent to a privacy notice |

## 7. Smart home

| Reads | Changes |
|---|---|
| `0x4045` device profile; `0x43AC` pairing code | `0x4041`, `0x4042`, `0x4043` remove, add, change devices; `0x4044`, `0x4048`, `0x404C` scan, begin and end; `0x404A` identify; `0x4100` choose the radio coordinator; `0x43AA` notice |
| | rooms: `0x4051`, `0x4052`, `0x4053`, `0x4054` |
| | one-touch scenes: `0x4071`, `0x4073` to `0x4078`, `0x407A` |
| | automations: `0x4082`, `0x4083`, `0x4084`, `0x4086` to `0x4089`, `0x408A`, `0x408B`, `0x408D`, `0x408E` |

## 8. Units with speaker, mobile, telephony or USB functions

| Function | Numbers |
|---|---|
| Speaker | `0x4281`, `0x4284` to `0x4289`, `0x428A` |
| Mobile modem, older set | `0x4099`, `0x4254` to `0x4259`, `0x425A` to `0x425F`, `0x4260`, `0x4290`, `0x42C0` to `0x42C6`, `0x42C8` to `0x42CF`, `0x4304`, `0x4305`, `0x4320` |
| Text messages | `0x4307` to `0x4309`, `0x4312`, `0x4313` |
| Mobile modem, newer set | `0x42EF`, `0x4341`, `0x4344` to `0x4347`, `0x4349`, `0x434A`, `0x434C`, `0x4351`, `0x4353` to `0x4356`, `0x435A` to `0x435C`, `0x4395` to `0x439A`, `0x439C` |
| Telephony | `0x429A`, `0x429B`, `0x42A2` to `0x42A4`, `0x42A6` to `0x42B8`, `0x42BD` to `0x42BF`, `0x42D3` to `0x42DB`, `0x42DE`, `0x42DF`, `0x42E2` to `0x42E9` |
| USB storage | `0x42BA`, `0x42BC`, `0x432C`, `0x4380`, `0x4382`, `0x4384` |

These sets contain changes that can cost money (sending messages, ringing, unlocking a SIM card with a limited number of tries). None of them exists on the test model.
