import { Stack } from "@chakra-ui/react"
import { Group, GroupRow, Page, SyncStatus } from "@/components/chrome"
import type { UiSnapshot, UiWifiBand } from "@/lib/types"

type WifiProps = {
  snapshot: UiSnapshot
  refreshing: boolean
  onRefresh: () => void
}

function shown(value: string): string {
  return value.trim() !== "" ? value : "Not reported"
}

function bandValue(band: UiWifiBand): string {
  const parts: string[] = []
  if (band.ssid.trim() !== "") parts.push(band.ssid)
  if (band.channel.trim() !== "") parts.push(`ch ${band.channel}`)
  if (band.width.trim() !== "") parts.push(band.width)
  if (band.enabled === false) parts.push("Off")
  if (band.guest_on === true) {
    parts.push(band.guest_ssid.trim() !== "" ? `Guest ${band.guest_ssid}` : "Guest on")
  }
  return parts.length > 0 ? parts.join(" · ") : "Not reported"
}

export function Wifi({ snapshot, refreshing, onRefresh }: WifiProps) {
  const bands = snapshot.wifi_bands
  return (
    <Page
      title="Wi-Fi"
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
        <Group>
          <GroupRow label="SSID" value={shown(snapshot.ssid)} />
          <GroupRow label="Guest" value={shown(snapshot.guest)} />
          <GroupRow label="IoT" value={shown(snapshot.iot)} />
          <GroupRow label="MLO" value={shown(snapshot.mlo)} divided={false} />
        </Group>
        <Group>
          {bands.length === 0 ? (
            <GroupRow label="Bands" value="Not reported" divided={false} />
          ) : (
            bands.map((band, index) => (
              <GroupRow
                key={`${band.label}-${index}`}
                label={band.label}
                value={bandValue(band)}
                divided={index < bands.length - 1}
              />
            ))
          )}
        </Group>
        <Group>
          <GroupRow
            label="Fast Roaming (802.11r)"
            value={shown(snapshot.fast_roaming)}
          />
          <GroupRow label="Beamforming" value={shown(snapshot.beamforming)} />
          <GroupRow
            label="Client Isolation"
            value={shown(snapshot.client_isolation)}
            divided={false}
          />
        </Group>
      </Stack>
    </Page>
  )
}
