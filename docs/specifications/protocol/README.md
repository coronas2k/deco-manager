# Clean-room specification: local control of a TP-Link Deco mesh

This folder describes how an existing open-source control panel for TP-Link Deco mesh Wi-Fi works, in enough detail to build a compatible client without seeing that project. It covers the router protocol, the session rules, all known reads and writes, the safety system around writes, and the behaviour of the product.

It is neutral about language, framework and operating system. It does not propose a design.

## Scope

| In scope | Not in scope |
|---|---|
| Local protocol on UDP 20002 and SSH | the vendor's cloud, the web interface of the units |
| Reading, changing, diagnosing, history | visual design, texts of the original |
| Behaviour per platform | file compatibility with the original, its settings names, its server addresses |

The source of facts is that panel, called "the original" here (Apache-2.0). Which project and version it is, is recorded outside this repository. Its real-device evidence comes from **one installation**: two Deco M4R v2 units, US version, firmware 1.8.2 (Build 20251027 Rel. 36869). Other models are known only through upstream projects.

## Protocol for the implementer

The specification was written by one party who read the source. The implementer is another party and works from this folder only.

1. **Do not open** the repository of any other control panel, monitor or client for Deco routers, nor its documents, issues, releases, packages, screenshots or forks, nor a running copy. One of them is the original. Rule 6 covers the credited upstream projects; this project's own first version is free to use.
2. **Do not open** the notes of the specification's author. A record that links each requirement to its source is kept separately and is not for you.
3. If something is unclear, write the question down and send it to the specification side. The answer comes as a change to these files, never as code.
4. Do not ask a tool or a person to look something up in the source for you.
5. Public standards (SSH, zlib, JSON, IP), library documentation and your own observations on your own router are free to use. Record your observations with model and firmware.
6. Upstream projects are named in [credits](#upstream-credits) only for attribution. If you want to use one, check its license first and note what you took. Two of them are under the GPL.
7. Keep your own commit history from the first line. It documents independent work.

What was done: a separate party read the source, described behaviour in their own words, and left out code, comments, texts, internal names and test data. A script compared this folder with the source for shared word sequences and internal names. This describes a process. It is not a legal opinion, and nobody has declared the result cleared.

## How to read a requirement

> **XYZ-nnn** [READ-ONLY-SAFE · P1] Leave at least 400 ms ...

- **Number:** stable. A number is never reused.
- **Tag:** `READ-ONLY-SAFE` can be built without any ability to change the router. `WRITE` belongs to changing it. A read-only product skips all WRITE items.
- **Priority:** P1 is needed for safe and correct operation. P2 is expected of a good product. P3 is optional.
- **MUST, SHOULD, MAY** have their usual meaning (RFC 2119). A plain statement in a requirement counts as MUST.
- A few requirements go beyond the original, because the original has a weakness there. They say so.

Text, tables and diagrams outside numbered items explain them. Tables that a numbered item points to are binding.

## Evidence levels

| Code | Meaning |
|---|---|
| **DEV** | Seen by the original project on its real units (model and firmware above) |
| **UP** | Taken from an upstream project, usually on another model |
| **INF** | Concluded by the original project without direct observation |
| **AUT** | Concluded or advised by the author of this specification |
| **SW** | How the original software behaves or what it chose. Says nothing about routers |

A statement about the original software without a code is SW. Statements about router behaviour carry a code where it matters. DEV is one observation on one model. Test before you rely on it elsewhere.

## Conventions

- Opcodes are hexadecimal, `0x400F` or `400F`. Byte order on the wire is big-endian unless a table says otherwise.
- Names in `code style` inside router bodies are the router's own JSON keys and must be used exactly, including its spelling mistakes.
- Times: ms, s, min, h. Sizes: bytes.
- Example data are invented: `example.com`, documentation address ranges, locally administered MAC addresses.
- "The software", "the source", "the original" and "the panel" all mean the existing panel as described here. "You" is the implementer.

## Glossary

| Term | Meaning |
|---|---|
| Unit, node | one Deco device |
| Main unit | the unit that is the router. The only one the software talks to |
| Satellite | any other unit |
| Backhaul | the link between units, by cable or radio |
| Client | a device that uses the network |
| Host | the computer that runs the software |
| Link | one SSH connection with its channel and token |
| Session | the long-lived object that owns the link, the queue and the lock |
| Token | short text that the router gives for a link |
| Frame, packet | the outer and the inner layer of a message |
| Exchange | one request with its complete reply |
| Goodbye | a control frame by which the router ends a link |
| Login lock | state after a refused password: no login until the user acts |
| Back-off | growing pause after the phone app took the router's session |
| Release | giving the session back so the phone app can log in |
| Read | a request that changes nothing |
| Change, write | a request that can change the router |
| Area | a group of changes that is allowed or not |
| Ticket | permission for one write, made by the gate |
| Snapshot | the state read before a change |
| Read-back | the read that decides whether a change worked |
| Watched change | a change that is undone unless the user keeps it |
| Stop | state in which all changes are refused until the user looks |
| Quiet period, waiting window | time after a write in which the software does not log in |
| Stale | older than its window, shown with its time |

## Files

| File | Contents | Numbers |
|---|---|---|
| [01](01-system-overview.md) | Parts, data flow, trust boundaries, life of the process | SYS |
| [02](02-discovery-and-ssh.md) | Discovery, user name, SSH algorithms, port check | DSC, TRN |
| [03](03-framing-and-exchange.md) | Frames, packets, exchange, errors, test vectors | FRM |
| [04](04-session-lifecycle.md) | States, login lock, host key, release, back-off, firmware rule, queue | SES |
| [05](05-read-catalogue.md) | Every read with its fields | RD |
| [06](06-normalisation.md) | Decoding, units, special values, order | NRM |
| [07](07-polling-and-caching.md) | Windows, cache, priorities, polling | POL |
| [08](08-write-safety.md) | The system around changes | WSF |
| [09](09-write-catalogue.md) | Every write; guarded and never-send lists | WCT |
| [09b](09b-recorded-opcodes.md) | Known numbers that nothing uses | WCT |
| [10](10-features.md) | Features, one by one | FEA |
| [10b](10b-diagnostics-and-history.md) | Diagnosis, outages, speed test | DIA |
| [11](11-persistence.md) | Stored data, retention, backup | PER |
| [12](12-panel-platform.md) | Own login, interface, configuration, setup | PNL |
| [12b](12b-platform-differences.md) | Windows, Linux, containers, macOS, Android | PLT |
| [13](13-client-behaviour.md) | Behaviour of the screens | CLI |
| [14](14-test-and-simulator.md) | Simulator, failures, acceptance tests | SIM, T |
| [15](15-quirks-and-open-questions.md) | Incidents, quirks, contradictions, open questions | Q |
| [16](16-conformance-checklist.md) | All requirements in one list | all |

## Reading order

**Read-only monitor**

1. [01](01-system-overview.md) sections 1, 2 and 4.
2. [02](02-discovery-and-ssh.md) and [03](03-framing-and-exchange.md) completely. Reproduce the test vectors first.
3. [04](04-session-lifecycle.md). This is where a mistake locks the user out.
4. [07](07-polling-and-caching.md), then [05](05-read-catalogue.md) and [06](06-normalisation.md) for the features you show.
5. [10](10-features.md) for those features, and [10b](10b-diagnostics-and-history.md) if you diagnose or keep a history.
6. [09](09-write-catalogue.md) sections 5 and 6 only: the numbers you must refuse.
7. [12b](12b-platform-differences.md) for each platform you support.
8. [14](14-test-and-simulator.md): the tests of kind R. [15](15-quirks-and-open-questions.md): questions marked R.

**Full panel:** the same, then [08](08-write-safety.md) before any part of [09](09-write-catalogue.md). Start with one harmless write, the status light, and pass its tests before the next.

## Upstream credits

The original names these projects as sources of facts. The facts used here (numbers, field names, timings, behaviour) are marked UP. No text or code was copied.

| Project | License as recorded by the original | Contributed |
|---|---|---|
| averagenative/deco-local | MIT | opcode table, body forms, X60 |
| t0mer/Atlantis | Apache-2.0 | transport, M5 |
| mthsg/pydeco-tmp | MIT | transport |
| PedroGrilo/tplink-deco-dashboard | MIT | field meanings, X55 |
| ukbodypilot/deco-local | MIT | closing of the port after writes, X55 and M5 |
| Zoogara/deco-network-optimize | MIT | optimisation, X20-DSL |
| roquerodrigo/tplink-deco-api | MIT | field meanings, BE65 |
| msageha/tplink-deco-be85-api | AGPL-3.0, facts only | routes, components, and BE85 write behaviour (MLO, App QoS, guest, LED) |
| AlexandrErohin/TP-Link-Archer-C6U | recorded as MIT in one place and GPL-3.0 in another. Treat as GPL | older models |
| ropbear/tmpcli and a study by the UC Riverside security lab (CCS 2024) | reference only | protocol background, host key sizes |
| cloudflare/speedtest | MIT | method of the speed test |

These entries were taken from the original's records. The licenses were not checked again at the upstream projects.
