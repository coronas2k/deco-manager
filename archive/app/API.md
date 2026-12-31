# Deco — the underlying services (API map)

The app is a client for **five different services**. Every page in the app
reads its data through them, not from a local database.

```
┌──────────────┐   login / device list / app-service URL
│ Cloud (WAP)  │  n-wap-gw.tplinkcloud.com (+ regional)
└──────┬───────┘
       │ AppServiceURL + client cert (2-way TLS)
┌──────▼───────────────┐  remote control relay ("router server")
│ Router server (cloud) │  use1-api-router.i.tplinkcloud.com
└──────┬───────────────┘
       │ same request model
┌──────▼───────────────┐  TCP + TLS + SPAKE2+ login, method/subMethod/params
│ Local router stream  │  "TMP" packet protocol, opcode business requests
└──────┬───────────────┘
       │ discovery
┌──────▼───────────────┐
│ LAN discovery + tools│  UDP broadcast scan, port scan, ping, LAN speed test
└──────────────────────┘
```

## 1. Cloud account layer (TPAppCloud / "WAP")

Regional account gateways, hardcoded strings in `__cstring`
(evidence `ev_372643bc…`, addresses `0x103528035–0x10352811a`):

| Region | Base URL |
|---|---|
| Default | `https://n-wap-gw.tplinkcloud.com` |
| US East | `https://n-use1-wap-gw.tplinkcloud.com` |
| EU West | `https://n-euw1-wap-gw.tplinkcloud.com` |
| AP Singapore | `https://n-aps1-wap-gw.tplinkcloud.com` |
| Beta mirrors | `https://n-wap-beta.tplinkcloud.com`, `n-use1-wap-beta`, `n-aps1-wap-beta` |

Account requests are typed request/response classes (106 of them in
`__objc_methname`, addresses `0x103525e3f–0x103526cf9`), for example:

- `TPAppCloudLoginRequest/Response`, `TPAppCloudRegisterResponse`,
  `TPAppCloudRefreshTokenResponse` — password login, MFA
  (`checkMFACodeAndLoginWithCloudUserName:processId:code:mfaType:` at
  `0x1037601f2`), token refresh (`loginByTokenWithCloudUserName:` at
  `0x1037ecd1a`).
- `TPAppCloudGetDeviceListResponse` / `GetDeviceInfo` / `GetDeviceUserInfo` /
  `GetDeviceFeatureInfo` — the account's Deco networks and their capabilities.
- `TPAppCloudGetAppServiceURLResponse` / `GetAppServiceURLByAccountIdResponse`
  (method names `getAppServiceUrl` / `getAppServiceUrlById` at `0x103529780` /
  `0x1035297d8`) — hands the app the per-device relay URL used for remote
  management. The resolved URL+port is cached (`appServerUrlV2`,
  `resolvedAppServerUrl`, `MainAPPServerPortKey`, strings at `0x103529a9c` /
  `0x1036f71ee6d` / `0x1034772bf`).

A trusted-host allowlist pins the cloud:
`^(\S*\.)?tplinkcloud.com(/\S*)?$` (string at `0x103503c76`).

## 2. Backing services catalog (`CloudServiceConfig.plist`)

The bundle ships a service catalog with a stable `service_id` per feature
(region-prefixed hostnames; staging builds use the same keys with
`-staging` hosts, `CloudServiceConfig_Staging.plist`):

| service_id | URL | used for |
|---|---|---|
| `nbu.router-server` | `https://use1-api-router.i.tplinkcloud.com` | remote router control ("router server") |
| `nbu.homeshield` | `https://use1-homeshield.i.tplinkcloud.com` | HomeShield security / parental |
| `nbu.homeshield.auth` | `https://use1-homeshield-auth.i.tplinkcloud.com` | HomeShield auth |
| `nbu.config-service-v2` | `https://use1-cloud-config-api.i.tplinkcloud.com` | feature config |
| `nbu.cvm-server-v2` | `https://use1-cvm-api.i.tplinkcloud.com` | content filtering lists |
| `nbu.data-report-tp` | `https://da.i.tplinkcloud.com` | analytics |
| `nbu.alexa-router.api` | `https://api-alexa-router.tplinknbu.com` | Alexa skill |
| `nbu.iac.cloud.prd` | `https://iac-backend.tplinkcloud.com` | IoT/Alexa onboarding |
| `iot.app-notification-cloud.prd` | `https://api-app-notification.i.tplinknbu.com` | push notifications |
| `nbu.iot-security.appdevice-v2` | `https://use1-security.iot.i.tplinkcloud.com` | IoT device security |
| `nbu.payment-center-v2.i.prd` | `https://payment-center.i.tplinkcloud.com` | HomeShield Pro subscriptions |
| `nbu.ai-cn-assistant-api-v2` | `https://aps1-ai-cn-assistant-api.i.tplinkcloud.com` | AI assistant |
| `nbu.ai-speech-server-v2` | `wss://aps1-ai-speech-server.i.tplinkcloud.com` | AI speech |

## 3. Router control — request model

Both remote and local paths converge on the same client library
(`TPRouterServerClient` / `TMPClient`, classes at `0x1043a2bd8` / method list
`0x10327fb40`):

- Requests are `method` + `subMethod` + `params` — logged by the app as
  `TPLocalAccessStreamClient method:%@ subMethod:%@ params:%@`
  (string `0x103551e7c`).
- A request config carries `BaseURL` + `RelativeURL`
  (`TPRouterServerRequestConfig: BaseURL:%@ RelativeURL:%@`, string
  `0x103598650`).
- Responses come back as typed `TP…Response` objects; results are delivered
  to the UI as `userCommand<Name>Done:` notifications — e.g.
  `userCommandSpeedTestInfoGetDone:`, `userCommandSetGatewayDone:`,
  `userCommandDisconnectClient:` (152 method names in `__cstring` +
  `__objc_methname`).
- Business methods are addressed by **opcode**: the AI-QoS feature ships its
  mapping in `AIQoSConfig.bundle/AIQoSSDKAIQoSBusinessOpCodePlist.plist`
  (Deco column):

  | Business method | Deco opcode |
  |---|---|
  | `GetAIQoSMode` | `0x4378` |
  | `SetAIQoSInfo` | `0x4379` |
  | `RemoveModeItem` | `0x437A` |

  The full per-feature table is **not** shipped: the app fetches it from the
  router (`ActionOpCodeListGet`, strings `0x103530534`, `opCodeList`), caches
  it with a TTL (`retrieve-opcode-ttl`, `cache-opcode-execution-results`,
  `0x10352987c/0x1035298b3`) and can merge duplicate opcodes
  (`needMergedDuplicateOpCodeSet`, `0x1036765d1`). Requests are formed with
  paired codes (`fillingOPCode:inV1Code:v2Code:` at `0x1037956bc` — V1 and V2
  protocol generations), sequenced with tokens (`tryToSendTokenFree`,
  `stok`/`accessToken` properties), compressed
  (`updateCompressionInfoWithRequest:…`) and kept alive by
  `TMPHeartbeatRequestTask`.

## 4. Local router stream ("TPLocalAccess")

When client device is on the Deco's Wi-Fi, the same requests travel over a
local TCP stream (`TPLocalAccessTMPStreamTransport`, class
`0x104398728`, methods `connect`/`connectInternal`/`authenticate` at
`0x1027082c0/0x1027084b4/0x102708f64` — resolved from the relative method
list at `0x10327fb40`):

1. **Discover** — UDP broadcast scan on the subnet broadcast address
   (`sendTDPBroadcast`, `255.255.255.255` / `10.255.255.255` /
   `172.31.255.255` / `192.168.255.255`, strings `0x103420fa9`,
   `0x10341ee6e–0x10341eea3`), plus mDNS and a port scanner
   (`TPTreasureChestClient` Swift classes `DiscoverScanner`, `MDNSScanner`,
   `OpenPortScanner` at `0x1035c0360–0x1035c0ce0`; the IANA port
   description table shipped as `ports-info.json` feeds that scanner's UI).
2. **Connect** — raw TCP socket (CocoaAsyncSocket) upgraded to TLS 1.2
   (`kCFStreamSocketSecurityLevelTLSv1_2`, `0x103518977`); the router's cert
   is checked manually against the device's MAC list
   (`TPLocalAccessTLSEvaluator getMACListFromServerCert:` at `0x103551c70`).
3. **Authenticate** — SPAKE2+ password proof (`TPSpake2PProverTPLocalAccessConfig
   computeW0AndW1WithPasscode:andSalt:andIterations:` at `0x10359b602`),
   session keys derived with HKDF-SHA256
   (`calcHKDFSHA256WithData:andSalt:andInfo:andOutputLength:` at
   `0x1035515c8`), optional device-attestation check
   (`TPLocalAccessDACEvaluator verifyDACProof:…` at `0x1035519a4`) and NOC
   auth (`TPLocalAccessStreamClientNOCAuthConfig`). The cloud-side client
   cert for remote control is `tether-client.p12` in the bundle.
4. **Session** — TMP packet layers V1–V4 (`TMPLAppV1Layer`…`TMPLAppV4Layer`),
   hello/heartbeat keepalive (`helloWithTimeout:` at `0x10351e413`), then the
   method/subMethod/params requests above.

What is known: the router also
serves plain HTTP endpoints — logs at `http://<router>:30000/log_export/feedback.log`
(string `0x10344ff96`).

Update: the same TMP business protocol is reachable *without* the SPAKE2+/
TLS machinery through the unit's SSH daemon — published as pydeco-tmp
(see §7), which is how this app speaks the app channel. The raw-TCP
transport above remains the app's own path and is still not reimplemented.

## 5. Companion device APIs (onboarding IoT)

For pairing Kasa/Tapo devices the app switches to those devices' own local
HTTP APIs (strings `0x1035486d9–0x103548713`, `0x1035942e6`):

| Endpoint | Purpose |
|---|---|
| `http://<ip>:<port>/app/handshake1` | Kasa key handshake, step 1 |
| `http://<ip>:<port>/app/handshake2` | Kasa key handshake, step 2 |
| `http://<ip>:<port>/app/request?seq=<n>` | Kasa encrypted request |
| `http://<ip>/app?token=<t>` / `http://<ip>/app` | Tapo local request |

The internet speed test uses the NDT7 protocol over websockets
(`wss://…/ndt/v7/download`, `wss://…/ndt/v7/upload`, strings `0x1034de2f0` /
`0x1034de310`; Swift `NDT7` classes at `0x1032cd3d0–0x1032cf040`); the
router-run variant reports back through `userCommandSpeedTestInfoGetDone:`.

## 6. The Deco unit's own local web API 

The unit serves a **local web-management API** on plain HTTP — the API its
own built-in web page (`/webpages/index.html`) uses. This desktop build
does not call it. Mesh, clients, WAN, Wi-Fi and CPU are read over TMP
(§7). The notes below are the record of that web page, reversed from the
unit's own front-end scripts (pulled from the live unit at 192.168.15.165:
`js/libs/encrypt.js`, `js/libs/tpEncrypt.js`,
`modules/login/localLogin/{controllers,models}.js`, the per-module `models.js`)
and verified live: the three-step login handshake was executed from this codebase
against the real unit and answered `-5002 wrong password, failureCount=2
attemptsAllowed=8` — the unit decrypted the AES payload, verified the RSA sign and
the MD5 hash, and rejected only the (deliberately wrong) password. A controlled
browser login in the unit's own web page (evidence `ev_169ab4a13f21…`) captured the
exact wire format: the login POST carries a **form-urlencoded** `sign=…&data=…`
body (JSON bodies are refused with HTTP 403).

**Protocol** — `base` = `http://<unit-ip>`:

1. `POST {base}/cgi-bin/luci/;stok=/login?form=keys` with JSON
   `{"operation":"read"}` → `result.password = [RSA modulus, exponent]`
   (the *password* key).
2. `POST {base}/cgi-bin/luci/;stok=/login?form=auth` with JSON
   `{"operation":"read"}` → `result.key = [modulus, exponent]`, `result.seq`
   (the *sign* key + sequence counter).
3. `POST {base}/cgi-bin/luci/;stok=/login?form=login` with
   `sign=<hex>&data=<b64>` (form-urlencoded):
   - `data` = base64(AES-128-CBC-PKCS7(`{"params":{"password":<rsa-hex>},"operation":"login"}`)),
     key/iv = random 16-digit strings;
   - `password` = RSA-PKCS#1v1.5(admin password, password key), lowercase hex;
   - `sign` = RSA(`k=<key>&i=<iv>&h=<MD5('admin'+password)>&s=<seq+len(data)>`,
     sign key), split at 53 chars per RSA block, concatenated hex.
   - answer `{"data":…}` decrypts to `{stok}` on success, `error_code -5002`
     (wrong password, `failureCount`/`attemptsAllowed`, 8 allowed) or `-5003`/
     `-5007` (locked).
4. Session calls: `POST {base}/cgi-bin/luci/;stok=<stok>/<path>?form=<f>` with
   urlencoded `sign=RSA('h=<md5>&s=<seq+len>')&data=<b64>` over
   `{"operation":…,"params":…}`; answers `{"data":…}` decrypt to
   `{result:…, error_code:0}`; `{"data":""}` = session expired.

**Endpoints used** (field names from the unit's model mappings):

| Call | Path | Purpose |
|---|---|---|
| `mode()` | `/admin/device?form=mode` | sysmode / workmode |
| `device_info()` | `/admin/cloud_account?form=get_deviceInfo` | network name (base64) |
| `internet()` | `/admin/network?form=internet` | inet_status ONLINE/OFFLINE |
| `wan_ipv4()` | `/admin/network?form=wan_ipv4` | dial type, WAN IP |
| `device_list()` | `/admin/device?form=device_list` | all Deco units + topology (`role`, `previous` parent MAC, firmware, `need_to_upgrade`) |
| `client_list(mac)` | `/admin/client?form=client_list` (`params.device_mac` = `default` or one unit) | clients, live rates in Kbps |
| `performance()` | `/admin/network?form=performance` | CPU/memory fractions |
| `wlan()` | `/admin/wireless?form=wlan` | SSIDs (base64), guest/IoT/MLO flags, channels |
| `reboot(macs)` | `/admin/device?form=system` `{operation:"reboot", params:{mac_list:[{mac}]}}` | reboot one unit (the web UI's reboot module, up to ~2 min downtime) |

Other endpoints in the unit's web UI (not yet used by the app): firmware
download/upgrade (`/admin/cloud?form=firmware`, `firmware_status`), logs
(`/admin/log_export?form=feedback_log`, the same log endpoint the iOS app
references at port 30000), time settings, Wi-Fi transmit power, backup/restore.

What the local web API does **not** serve: the speed test, QoS settings,
parental controls, the message center and Wi-Fi name/password editing — those
travel over the app's private TMP stream or the cloud relay (sections 1–4).
The first four are now read through the app channel (§7); Wi-Fi editing
stays in the mobile app, stated honestly in the app's UI.

## 7. The Deco app channel — TMP over SSH (the app's second channel)

The app's own control protocol, reached locally without the SPAKE2+/TLS
transport of §4. 
Protocol per  **pydeco-tmp**
(github.com/mthsg/pydeco-tmp, MIT its
`transport.py`/`opcodes.py` carry the framing and the opcode registry):

1. **Transport** — the unit runs an SSH daemon (dropbear) on port **20001**;
   the app opens an SSH session with the **TP-Link account** credentials
   (`username = hex(SHA-1(email))`, `password = the account password`,
   one attempt) and tunnels to the TMP daemon at `127.0.0.1:20002`.
   After a successful sign-in the desktop stores that password in the macOS
   keychain and uses it on the next launch. The password is not written into
   the UI snapshot, the page, or logs.
   Key property: on this transport there is **no application handshake** —
   opening the channel is the connection. Sending the raw-TCP `[1,1,1,0]`
   CONNECT corrupts the session.
2. **Framing** — TMP type-5 packets: 16-byte big-endian header
   `[1][1][5][0][len u16][0][0][seq u32][crc u32]` (seq starts at 1; CRC-32
   computed over the packet with placeholder `0x5A6B7C8D`, written back at
   offset 12). Inside sits a 20-byte "business v2" header:
   `[1][2][opcode u16][ptype][err][txid u16][crc u32][total u32][offset u32]`
   — ptype 2 request / 5 response / 4 pull-next-fragment; `crc` = CRC-32 of
   the body (0 when empty); responses match by `txid` and may need
   PT_PULL reassembly. Type-4 keep-alives are answered with `[1,1,4,0]`.
3. **Session** — one ALLOC (opcode `0x0001`, empty body) returns a 32-hex
   token (kept, never resent). Reads are `{"config_version": <ms>}` and
   answer `{"error_code": 0, "result": …}`.

**Reads the app uses** (`tmp.rs`, read-only — writes stay off this
channel; pydeco gates them behind explicit confirmation and most payload
shapes are still unconfirmed by capture):

| Opcode | Read | Serves |
|---|---|---|
| `0x4001` | system info (`group_data`, `operation_mode`, `working_status`) | network name, mode; internet only when `working_status` is online or offline |
| `0x4004` | WAN/LAN status (`wan`, `lan`) | dial type (`dial_type`; `dynamic_ip` is Dynamic IP), address, gateway, and DNS from `wan.ip_info`; LAN address from `lan.ip_info`; internet from `ipv4.inet_status` when that object is present |
| `0x4009` | radio info (`band2_4`, `band5_1`, `band6`, each with `host` / `guest`) | SSID, guest, channel, width |
| `0x400F` | Deco units (`device_list`) | Dashboard, Deco Units |
| `0x4010` | speed-test results (`down_speed`, `up_speed`, `ping_time`, `last_speed_test_time`) | Dashboard card (last measured) |
| `0x4012` | clients (`client_list`) | Clients page |
| `0x4028` | message center (`message_list`) | the Messages page |
| `0x40A0` | operation mode (`mode`) | mode label |
| `0x4219` | QoS bandwidth (`upstream_bandwidth`, `downstream_bandwidth`) | Dashboard card |
| `0x4270` | parental controls (`owner_list`) | Dashboard card (profiles) |
| `0x42F0` | Wi-Fi band settings (`band2_4`, `band5`, `band6`, plus `iot` and `mlo`) | fills guest, IoT, and MLO when `0x4009` omits them |
| `0x4317` | per-device resources (filtered by `device_id`) | CPU / memory |

The app reaches the SSH layer through the system `ssh` binary with a
`-L` forward (one password prompt, pubkey disabled, host key ignored
because dropbear regenerates it on reboot). On this unit, speed test, messages, QoS and parental reads
already answered over this channel. The mesh opcodes are the ones pydeco
marked live-confirmed; their field names are mapped defensively because
the captured payload shapes are not published in full. Discovery looks
for port 20001 and does not send HTTP. Reboot is not offered.
The window is the Tauri app in `desktop/`.
