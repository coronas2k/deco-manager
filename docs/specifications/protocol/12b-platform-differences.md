# 12b. Platform differences

This file says how the source behaves on each platform, what it does not support there, and where it is silent. The rules are written for any implementation. "Silent" means that neither its code nor its documents cover the case: decide it yourself and test it.

Evidence codes are defined in the [README](README.md#evidence-levels). None of these platform statements were re-tested for this specification. They come from reading the code, its tests and its documents.

## 1. Summary

| | Linux | Linux container | Windows 10/11, 64-bit | macOS | Android |
|---|---|---|---|---|---|
| Role | server | server | server | simulated router only | viewer for a server elsewhere |
| Real router | yes | yes, with host networking | yes | refused by setup and launcher | through the server |
| Checked by its authors on a real router | yes | the container host was not verified | reads and few changes; "little testing" by their own words | no | not stated in detail |
| Echo and route trace | system tools | tools inside the image | system tools | not supported (see 4.4) | none |
| Neighbour table | yes | yes, the host's | yes | no | none |
| Link-speed check in the speed test | yes | yes | no | no | none |
| Runs in the background | service unit | restart policy | open window, or a shortcut in the start-up folder | open terminal | no background work |
| Processors | 64-bit x86 and ARM, glibc 2.34 or later, or musl | 64-bit x86 and ARM | 64-bit x86 | not stated | any |

- **PLT-001** [READ-ONLY-SAFE · P1] The router protocol ([02](02-discovery-and-ssh.md) to [04](04-session-lifecycle.md)) MUST behave the same on every platform. The source has no platform branch in discovery, SSH, framing or session code.
- **PLT-002** [READ-ONLY-SAFE · P1] A feature that a platform cannot support MUST report "unavailable" there. It MUST NOT return a wrong result, such as packet loss when the tool is missing.
- **PLT-003** [WRITE · P1] If a platform cannot tell the software its own network addresses, changes that could cut the user off MUST be refused on it. This is the source's stated reason for allowing only the simulator on macOS and in desktop container products.

The macOS reason needs care. The documents say the checks cannot see the network there, but the address listing used by the code is a general runtime function. The real gap in the code is the neighbour table and the echo options (AUT). Whether the rest works on macOS is untested.

## 2. Local network and subnet detection

- **PLT-010** [READ-ONLY-SAFE · P1] List the computer's IPv4 interfaces with address, mask and name, without the loopback. Use the real mask of each interface, not an assumed /24.
- **PLT-011** [READ-ONLY-SAFE · P2] Count as a home network only 10.0.0.0/8, 172.16.0.0/12 and 192.168.0.0/16. This leaves out link-local addresses and the 100.64.0.0/10 range used by providers and some tunnels.
- **PLT-012** [READ-ONLY-SAFE · P2] Sort virtual adapters last: virtual switches, virtual machines, containers, bridges, Linux subsystems and tunnels. They are recognised by name only, so this is a guess and the user can choose another.
- **PLT-013** [READ-ONLY-SAFE · P2] Read the interface list when it is needed, not once at start. Addresses change.
- **PLT-014** [READ-ONLY-SAFE · P2] A container needs the host's real network. In a separate container network, discovery, interface checks and "which device is asking" all give wrong answers. With a desktop container product, "host" networking means the hidden virtual machine, so it does not help.

Silent: several home networks at once with overlapping ranges, a VPN that captures local traffic (the documents only say to turn it off), and IPv6-only local networks.

Some newer systems ask the user before an app may reach the local network. The source meets this only on Android (section 7). A desktop app must expect such a prompt and treat a refusal as "no answer from the router" with a helpful text (AUT).

## 3. Neighbour table

It answers one question: which MAC address uses this local address now? The router's client list can keep an old address after a lease renewal, so matching by address alone can pick the wrong device.

| Platform | Source of the data | Rules |
|---|---|---|
| Linux | the kernel's ARP text table | skip entries flagged incomplete and all-zero addresses |
| Windows | the system ARP tool, asked for one address | 2 s limit, result kept 5 s. Recognise rows by shape. Skip all-zero and broadcast. If interfaces disagree, the answer is unknown. Not used for loopback |
| others | none | unknown |

- **PLT-020** [WRITE · P1] Use the neighbour table for "is this the device you are using" before a block or similar change. If the answer is unknown, fall back to the address match. Never guess.
- **PLT-021** [READ-ONLY-SAFE · P2] Only read the local table. Do not send packets for it.

IPv6 neighbours are not looked up on any platform.

## 4. Echo and route trace

General rules are in [10b](10b-diagnostics-and-history.md). The differences:

| | Linux | Windows |
|---|---|---|
| Tool lookup | by name on the search path | by full path in the system folder. The Windows folder comes from the environment, else `C:\Windows` |
| Environment passed | search path and a neutral locale | Windows folder and search path |
| Interval | 200 ms | fixed at about 1 s by the tool |
| Time limit for a series | count × 200 ms + wait + 2 s | count × max(1 s, wait) + 2 s |
| Do not fragment | IPv4 and IPv6 | IPv4 only. For IPv6 the test is "unavailable" |
| Payload | 0 to 65,507 bytes | same |
| Result taken from | the summary line | the reply lines only |
| Language | fixed by the neutral locale | localised. Recognise a reply by its shape: a number after `=` or `<`, then a unit |
| Below 1 ms | exact | 0.5 ms is used |
| Exit code | used for the single echo | ignored: it can say success for "unreachable" |
| "Packet too big", "no route" | recognised | recognised in English only. Otherwise it counts as loss |
| Path MTU from a trace | yes | no |
| Route trace timing | 25 s in total | 1 s per probe, 3 probes per hop, 8 hops, 25 s in total |

- **PLT-030** [READ-ONLY-SAFE · P1] Never decide "reachable" on Windows from the exit code or from translated words.
- **PLT-031** [READ-ONLY-SAFE · P2] Start tools without showing a window.
- **PLT-032** [READ-ONLY-SAFE · P2] If the trace is stopped by its time limit, use the hops printed so far. The source measured that this works on Windows 11 (DEV).

### 4.1 Permission to send echo requests on Linux

Order of the self-test: send one echo to loopback. If it fails, the state is "unavailable". Otherwise it is "privileged" if the process is root or the tool is set-user-id, "unprivileged" if the process's group is inside the kernel's allowed range for echo sockets, and "privileged" in all other cases. A tool that has a file capability can be named wrongly, which does no harm.

### 4.2 Service unit

The unit gives the service the raw-network capability and nothing else, so the echo works whatever the kernel range is.

### 4.3 Container

The image contains the echo and trace tools and runs as a normal user. The echo needs the raw-network capability in the container. Forbidding new privileges would break it. The source notes that this was not verified on its own container host.

### 4.4 macOS

There is no branch for macOS. The Linux options are passed as they are. Some of them are not accepted there or have another unit for the wait time, and the trace tool has another name (AUT). Expect "unavailable". An implementation that supports macOS MUST write and test its own options and parser, or send echo requests itself.

- **PLT-033** [READ-ONLY-SAFE · P2] Prefer sending echo requests from the program itself where the platform allows it without special rights. This avoids all parsing above (AUT).

## 5. Files, permissions and secrets

| | Linux service | Container | Windows |
|---|---|---|---|
| Settings with the router password | beside the program, readable by root and the service group | in the folder with the container definition | in the program folder |
| Database | private state folder, mode 0700, new files private | named volume owned by the normal user | in the program folder |
| Protection | permissions, a locked-down service, a separate user | container user | none of its own. The user is told to choose a private folder that is not synchronised to a cloud |

- **PLT-040** [READ-ONLY-SAFE · P1] On every platform the router password MUST be readable only by the user who runs the software. File modes do not do this on Windows, so rely on the user profile or on the system's secret store there.
- **PLT-041** [READ-ONLY-SAFE · P2] Warn against folders that are synchronised or shared.

The source does not use a system secret store on any platform. It keeps the password in clear in a settings file. That is a choice, not a requirement: a desktop app SHOULD use the secret store of the platform (AUT) and keep only the address and account name elsewhere. Decide what happens when the store is locked or missing, which is common on Linux without a desktop session. The source is silent on that.

- **PLT-042** [READ-ONLY-SAFE · P2] A bind-mounted folder that the container runtime creates belongs to root, and a normal user cannot write to it. Use a named volume or set the owner first.

## 6. Running, sleep and network changes

### 6.1 Background and start-up

| Platform | How | Stop signal |
|---|---|---|
| Linux service | starts after the network is up, restarts 10 s after a failure | terminate signal, 30 s to finish |
| Container | restarts unless stopped by the user, a small init process collects finished tools | terminate signal, 30 s |
| Windows | a window that must stay open. Start with Windows through a shortcut | interrupt, break, or closing the window |
| by hand | terminal | interrupt |

- **PLT-050** [READ-ONLY-SAFE · P1] Closing the window or stopping the service MUST release the router session first ([04](04-session-lifecycle.md)). Each platform tells a program about this in another way, so test each.
- **PLT-051** [READ-ONLY-SAFE · P2] On Linux, do not handle the hang-up signal, so that the software can keep running after its terminal closes if the user asked for that.
- **PLT-052** [READ-ONLY-SAFE · P2] At computer start the network may not be ready. Wait for the address as in PNL-082.

There is no tray icon and no Windows service. Schedules, history and backups run only while the program runs and the computer is awake.

### 6.2 Sleep and resume

The source has no code that listens for sleep or resume. What happens follows from its other rules:

| Part | After resume |
|---|---|
| Router session | the old connection is dead. The next request or keep-alive notices it, and a normal reconnect follows. It may first wait for a request limit (AUT) |
| Schedules | an entry that is more than 5 minutes late is recorded as missed and not run |
| Connection history | a gap. Missing minutes are "not measured", not an outage |
| Backup | the nightly timer can fire late, by up to the time asleep on some systems (AUT). A missing copy of today is made at the next program start |
| Undo timer of a change | the deadline is a clock time. An undo that is due late is handled by the restart and late rules in [08](08-write-safety.md) |

- **PLT-060** [READ-ONLY-SAFE · P1] After resume, treat the router connection as unknown. Close it and reconnect on the next need, under the normal back-off and login-lock rules. Do not count the time asleep as an outage or as failures (AUT).
- **PLT-061** [WRITE · P1] While a change is running or waits for a decision, tell the user not to stop the software or let the computer sleep. If the platform allows it, keep the computer awake for that time (the second part is AUT, the source only warns).
- **PLT-062** [READ-ONLY-SAFE · P2] If the vendor app might have taken the session during sleep, the normal "app holds the session" handling applies. Do not log in at once in a loop.

### 6.3 Network change

Also silent, except for the launcher's address wait. A laptop that joins another network would keep trying the configured router address.

- **PLT-063** [READ-ONLY-SAFE · P1] Before the first login after a network change, run discovery and check the host key. Never send the password to a device whose key does not match ([04](04-session-lifecycle.md)). This protects a laptop on a foreign network that uses the same address range (AUT; the key check itself is SW).
- **PLT-064** [READ-ONLY-SAFE · P2] If the computer has no address in the router's network, say so and wait. Do not report the router as failed (AUT).

### 6.4 Wired or wireless

- **PLT-065** [WRITE · P1] For changes of internet, local network, address server, IPv6 or Wi-Fi settings, advise a computer connected by cable to the main unit with no VPN. If the host is cut off, nothing can undo the change. The software cannot reliably find out on Windows whether a cable is used (SW).

## 7. Android wrapper

The Android app contains no router code. It shows the server's web interface in a full-screen browser view. It needs Android 10 (API 29) and targets API 36. The authors do not raise the target to 37, because local network access then needs a permission asked at run time.

- **PLT-070** [READ-ONLY-SAFE · P2] On first start ask for the server address. Accept `http` or `https`. With no scheme use `http`. With no port use the product's port for `http` and 443 for `https`. Drop path, query and fragment.
- **PLT-071** [READ-ONLY-SAFE · P1] Refuse an address with user information, a backslash, an invalid port, an invalid host label, or a host that ends in a number but is not a plain dotted IPv4 address without leading zeros. Such forms are read differently by different parsers. IPv6 literals are not supported.
- **PLT-072** [READ-ONLY-SAFE · P1] Without encryption (`http`), accept only addresses that cannot be on the internet: private IPv4 ranges, loopback, names without a dot, and names ending in `.local`, `.lan` or `.home.arpa`. For other hosts require `https`, and tell the user this specific reason.
- **PLT-073** [READ-ONLY-SAFE · P1] The view stays on the saved origin (scheme, host and port). A link to another web address opens in the browser only if the user tapped it and it is not a redirect. Everything else is blocked.
- **PLT-074** [READ-ONLY-SAFE · P2] Switch off file access, content access, mixed content and extra windows. Exclude all data from cloud backup and device transfer. The only permission is internet access.
- **PLT-075** [READ-ONLY-SAFE · P2] If the page cannot be loaded, or its certificate is bad, show a screen with the address, "try again" and "change address". Never show the browser view's own error page.
- **PLT-076** [READ-ONLY-SAFE · P3] "Back" goes back in the page, then leaves the app. The address can also be changed from the launcher icon. Save the login cookie when the app goes to the background. A new address starts with a fresh view. If the view's process dies, start again.
- **PLT-077** [READ-ONLY-SAFE · P3] The page tells the app whether it is dark, so the system bars match.

Silent: notifications, background work, finding the server automatically, and use away from home. None exist.

## 8. Packages and updates

| Package | Contents | Update by the user |
|---|---|---|
| Container image | 64-bit x86 and ARM, normal user, health check every 30 s | pull and start again |
| Portable server bundle | needs a separately installed runtime (Node.js 22.19 or later) | replace program folders, keep data and settings |
| Windows archive | the same with its own runtime, unsigned, started by double-click | same, by hand |
| Android package | signed with the project's key | install the newer file |

- **PLT-080** [READ-ONLY-SAFE · P2] An update MUST keep settings and data. Update only when no change is active or undecided.
- **PLT-081** [READ-ONLY-SAFE · P2] Publish nothing until every package of that version was built and started once in simulated mode. The source starts its Windows archive from a path with spaces and special characters, without an installed runtime.
- **PLT-082** [READ-ONLY-SAFE · P2] Check downloaded build inputs against a fixed checksum.
- **PLT-083** [READ-ONLY-SAFE · P3] Version numbers used by an operating system to order updates must always grow.

There is no automatic update and no update check on any platform. The Windows files are not signed, so the system warns. The source has no macOS package and nothing for iOS.

## 9. Not supported, by platform

| Platform | Not supported |
|---|---|
| Windows | link-speed check, path MTU from traces, IPv6 large-packet test, "too big" and "no route" detail on systems not in English, wired-link check, running as a service, 32-bit and ARM packages |
| Linux | nothing named. Without the echo and trace tools, parts of the diagnosis are unavailable |
| Container | desktop container products with a real router, other than host networking |
| macOS | a real router, neighbour table, echo and trace, packages |
| Android | everything except viewing |
| iOS | no app, and no statement about using the web interface there |
