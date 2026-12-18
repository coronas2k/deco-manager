import { Alert, Stack } from "@chakra-ui/react"
import { Group, GroupRow, Page } from "@/components/chrome"
import { rateLabel, resourceLabel } from "@/lib/format"
import type { UiSnapshot } from "@/lib/types"

type DashboardProps = {
  snapshot: UiSnapshot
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

export function Dashboard({ snapshot }: DashboardProps) {
  const unitsOnline = snapshot.units.filter((u) => u.online).length
  const unitsVal = snapshot.units_reported
    ? `${unitsOnline}/${snapshot.units.length} online`
    : "Not reported"
  const clientsVal = snapshot.clients_reported
    ? `${snapshot.clients.length} online`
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
  if (snapshot.speed_down !== null || snapshot.speed_up !== null) {
    const down = snapshot.speed_down !== null ? rateLabel(snapshot.speed_down) : "Not reported"
    const up = snapshot.speed_up !== null ? rateLabel(snapshot.speed_up) : "Not reported"
    const ping =
      snapshot.speed_ping !== null && snapshot.speed_ping > 0
        ? ` · ${Math.round(snapshot.speed_ping)} ms`
        : ""
    rows.push(["Last speed test", `Down ${down} · Up ${up}${ping}`])
  }
  if (snapshot.parental.trim() !== "") rows.push(["Parental controls", snapshot.parental])

  const showErrorAlert =
    snapshot.status === "failed" && snapshot.error.trim() !== ""

  return (
    <Page title="Dashboard">
      <Stack gap="3">
        {showErrorAlert ? (
          <Alert.Root status="error">
            <Alert.Indicator />
            <Alert.Content>
              <Alert.Description>{snapshot.error}</Alert.Description>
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
