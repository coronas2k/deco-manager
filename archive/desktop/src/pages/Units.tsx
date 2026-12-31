import { Alert, Badge, Flex, Stack, Text } from "@chakra-ui/react"
import { Group, GroupRow, Page, SyncStatus } from "@/components/chrome"
import { rateLabel, resourceLabel, unitTitle } from "@/lib/format"
import type { UiSnapshot, UiUnit } from "@/lib/types"

type UnitsProps = {
  snapshot: UiSnapshot
  refreshing: boolean
  onRefresh: () => void
}

function UnitRow({ unit, divided }: { unit: UiUnit; divided: boolean }) {
  const detail = [unit.model, unit.mac, unit.firmware, unit.hardware]
    .map((part) => part.trim())
    .filter((part) => part !== "")
    .join(" · ")
  const depth = Math.min(Math.max(unit.depth, 0), 4)
  const upgradeLabel = unit.new_version.trim()
    ? `Update ${unit.new_version.trim()}`
    : "Update available"
  const telemetryParts: string[] = []
  if (unit.cpu !== null || unit.mem !== null) {
    telemetryParts.push(`CPU / RAM ${resourceLabel(unit.cpu, unit.mem)}`)
  }
  if (unit.down_kbps !== null || unit.up_kbps !== null) {
    const down = unit.down_kbps !== null ? rateLabel(unit.down_kbps) : "—"
    const up = unit.up_kbps !== null ? rateLabel(unit.up_kbps) : "—"
    telemetryParts.push(`Down ${down} · Up ${up}`)
  }
  const telemetry = telemetryParts.join(" · ")

  return (
    <Flex
      align="center"
      justify="space-between"
      gap="3"
      minH="12"
      ps={`${12 + depth * 16}px`}
      pe="3"
      py="2"
      borderBottomWidth={divided ? "1px" : "0"}
      borderColor="border"
    >
      <Stack gap="0" minW="0">
        <Text fontWeight="medium" truncate>
          {depth > 0 ? (
            <Text as="span" color="fg.muted" me="1.5" aria-hidden>
              ↳
            </Text>
          ) : null}
          {unitTitle(unit.nickname, unit.main)}
        </Text>
        <Text fontSize="xs" color="fg.muted" truncate>
          {detail}
        </Text>
        {unit.ip.trim() !== "" ? (
          <Text fontSize="xs" color="fg.muted" fontVariantNumeric="tabular-nums">
            {unit.ip}
          </Text>
        ) : null}
        {unit.signal.trim() !== "" ? (
          <Text fontSize="xs" color="fg.muted">
            {unit.signal}
          </Text>
        ) : null}
        {telemetry !== "" ? (
          <Text fontSize="xs" color="fg.muted" fontVariantNumeric="tabular-nums">
            {telemetry}
          </Text>
        ) : null}
      </Stack>
      <Flex gap="1.5" flexShrink={0} align="center" wrap="wrap" justify="flex-end">
        {unit.need_upgrade ? (
          <Badge variant="subtle" colorPalette="orange">
            {upgradeLabel}
          </Badge>
        ) : null}
        <Badge variant="subtle" colorPalette={unit.main ? "cyan" : "gray"}>
          {unit.main ? "Main" : "Satellite"}
        </Badge>
        <Badge variant="subtle" colorPalette={unit.online ? "green" : "red"}>
          {unit.online ? "Online" : "Offline"}
        </Badge>
      </Flex>
    </Flex>
  )
}

export function Units({ snapshot, refreshing, onRefresh }: UnitsProps) {
  const showSyncAlert =
    !snapshot.units_reported && snapshot.sync_summary.trim() !== ""
  const showNotReported = !snapshot.units_reported && !showSyncAlert
  const showEmptyMesh = snapshot.units_reported && snapshot.units.length === 0
  const showRows = snapshot.units_reported && snapshot.units.length > 0

  return (
    <Page
      title="Deco Units"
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
        {showSyncAlert ? (
          <Alert.Root status="warning">
            <Alert.Indicator />
            <Alert.Content>
              <Alert.Description>{snapshot.sync_summary}</Alert.Description>
            </Alert.Content>
          </Alert.Root>
        ) : null}
        {showNotReported ? (
          <Text color="fg.muted">Not reported</Text>
        ) : null}
        {showEmptyMesh ? (
          <Text>No Deco units are connected to this network.</Text>
        ) : null}
        {showRows ? (
          <Group>
            {snapshot.units.map((unit, index) => (
              <UnitRow
                key={unit.mac || `${unit.ip}-${unit.model}`}
                unit={unit}
                divided={index < snapshot.units.length - 1}
              />
            ))}
          </Group>
        ) : null}
        {(() => {
          const systemRows: [string, string][] = []
          if (snapshot.wireless_link.trim() !== "") {
            systemRows.push(["Wireless backhaul", snapshot.wireless_link])
          }
          if (snapshot.led_schedule.trim() !== "") {
            systemRows.push(["Unit LEDs", snapshot.led_schedule])
          }
          if (snapshot.auto_update.trim() !== "") {
            systemRows.push(["Auto-update", snapshot.auto_update])
          }
          if (snapshot.reboot_schedule.trim() !== "") {
            systemRows.push(["Scheduled reboot", snapshot.reboot_schedule])
          }
          if (snapshot.timezone.trim() !== "") {
            systemRows.push(["System time", snapshot.timezone])
          }
          if (systemRows.length === 0) return null
          return (
            <Group>
              {systemRows.map(([label, value], index) => (
                <GroupRow
                  key={label}
                  label={label}
                  value={value}
                  divided={index < systemRows.length - 1}
                />
              ))}
            </Group>
          )
        })()}
        {snapshot.firmware_reported && snapshot.firmware_list.length > 0 ? (
          <Stack gap="1.5">
            <Text
              px="1"
              fontSize="xs"
              fontWeight="semibold"
              color="fg.muted"
              textTransform="uppercase"
              letterSpacing="0.04em"
            >
              Firmware
            </Text>
            <Group>
              {snapshot.firmware_list.map((fw, index) => {
                const label = [fw.model, fw.hardware].filter(Boolean).join(" · ") || "Deco"
                const version = fw.current_version || "—"
                return (
                  <Flex
                    key={`${fw.model}-${fw.hardware}-${index}`}
                    align="center"
                    justify="space-between"
                    gap="3"
                    minH="36px"
                    px="3"
                    py="1.5"
                    borderBottomWidth={index < snapshot.firmware_list.length - 1 ? "1px" : "0"}
                    borderColor="border"
                  >
                    <Text color="fg.muted" truncate>
                      {label}
                    </Text>
                    <Flex align="center" gap="2" flexShrink={0}>
                      <Text fontSize="xs" fontVariantNumeric="tabular-nums">
                        {version}
                      </Text>
                      {fw.need_upgrade ? (
                        <Badge variant="subtle" colorPalette="orange" size="xs">
                          {fw.new_version ? `Update ${fw.new_version}` : "Update available"}
                        </Badge>
                      ) : (
                        <Badge variant="subtle" colorPalette="green" size="xs">
                          Up to date
                        </Badge>
                      )}
                    </Flex>
                  </Flex>
                )
              })}
            </Group>
          </Stack>
        ) : null}
      </Stack>
    </Page>
  )
}
