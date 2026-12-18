import { Alert, Stack } from "@chakra-ui/react"
import { Group, GroupRow, Page, SyncStatus } from "@/components/chrome"
import { formatTimestamp, rateLabel, resourceLabel } from "@/lib/format"
import type { UiSnapshot } from "@/lib/types"

type DashboardProps = {
  snapshot: UiSnapshot
  refreshing: boolean
  onRefresh: () => void
}

function internetValue(internet: string): string {
  if (internet === "online") return "Online"
  if (internet === "offline") return "Offline"
  return "Not reported"
}

function qosValue(down: number | null, up: number | null): string {
  if (down === null && up === null) return "Not reported"
  const downText = down !== null ? rateLabel(down) : "Not reported"
  const upText = up !== null ? rateLabel(up) : "Not reported"
  return `Down ${downText} · Up ${upText}`
}

function speedTestValue(snapshot: UiSnapshot): string | null {
  if (snapshot.speed_down !== null || snapshot.speed_up !== null) {
    const down =
      snapshot.speed_down !== null ? rateLabel(snapshot.speed_down) : "Not reported"
    const up =
      snapshot.speed_up !== null ? rateLabel(snapshot.speed_up) : "Not reported"
    const parts = [`Down ${down}`, `Up ${up}`]
    if (snapshot.speed_ping !== null && snapshot.speed_ping > 0) {
      parts.push(`${Math.round(snapshot.speed_ping)} ms`)
    }
    const label = snapshot.speedtest_label.trim()
    const score = snapshot.speed_score !== null ? `${snapshot.speed_score}/60` : ""
    if (label && score) {
      parts.push(`${label} (${score})`)
    } else if (label) {
      parts.push(label)
    } else if (score) {
      parts.push(score)
    }
    const when = formatTimestamp(snapshot.speed_when_unix)
    if (when) {
      parts.push(when)
    }
    return parts.join(" · ")
  }
  if (snapshot.speedtest_label.trim() === "no result") {
    return "No result"
  }
  return null
}

export function Dashboard({ snapshot, refreshing, onRefresh }: DashboardProps) {
  const unitsOnline = snapshot.units.filter((u) => u.online).length
  const unitsVal = snapshot.units_reported
    ? `${unitsOnline}/${snapshot.units.length} online`
    : "Not reported"
  const onlineClients = snapshot.clients.filter((c) => c.online).length
  const clientsVal = snapshot.clients_reported
    ? onlineClients === snapshot.clients.length
      ? `${onlineClients} online`
      : `${onlineClients}/${snapshot.clients.length} online`
    : "Not reported"
  const ssidVal = snapshot.ssid.trim() !== "" ? snapshot.ssid : "Not reported"
  const wan = snapshot.wan.trim() !== "" ? snapshot.wan : "Not reported"

  const rows: [string, string][] = [
    ["Internet", internetValue(snapshot.internet)],
    ["WAN", wan],
  ]
  if (snapshot.gateway.trim() !== "") rows.push(["Gateway", snapshot.gateway])
  if (snapshot.dns.trim() !== "") rows.push(["DNS", snapshot.dns])
  if (snapshot.lan.trim() !== "") rows.push(["LAN", snapshot.lan])
  if (snapshot.mode.trim() !== "") rows.push(["Mode", snapshot.mode])
  if (snapshot.network_name.trim() !== "") rows.push(["Network", snapshot.network_name])
  rows.push(
    ["Deco units", unitsVal],
    ["Clients", clientsVal],
    ["Main Wi-Fi", ssidVal],
    ["CPU / RAM", resourceLabel(snapshot.cpu, snapshot.mem)],
    ["QoS bandwidth setting", qosValue(snapshot.qos_down, snapshot.qos_up)],
  )
  const speedText = speedTestValue(snapshot)
  if (speedText !== null) {
    rows.push(["Last speed test", speedText])
  }
  if (snapshot.parental.trim() !== "") rows.push(["Parental controls", snapshot.parental])

  const showErrorAlert =
    snapshot.status === "failed" && snapshot.error.trim() !== ""
  const showSyncWarning = snapshot.sync_summary.trim() !== ""

  return (
    <Page
      title="Dashboard"
      trailing={
        <SyncStatus
          pulledAtUnix={snapshot.pulled_at_unix}
          connected={snapshot.status === "connected"}
          refreshing={refreshing}
          onRefresh={onRefresh}
        />
      }
    >
      <Stack gap="3">
        {showErrorAlert ? (
          <Alert.Root status="error">
            <Alert.Indicator />
            <Alert.Content>
              <Alert.Description>{snapshot.error}</Alert.Description>
            </Alert.Content>
          </Alert.Root>
        ) : null}
        {showSyncWarning ? (
          <Alert.Root status="warning">
            <Alert.Indicator />
            <Alert.Content>
              <Alert.Description>{snapshot.sync_summary}</Alert.Description>
            </Alert.Content>
          </Alert.Root>
        ) : null}
        <Group>
          {rows.map(([label, value], index) => (
            <GroupRow
              key={label}
              label={label}
              value={value}
              divided={index < rows.length - 1}
            />
          ))}
        </Group>
      </Stack>
    </Page>
  )
}
