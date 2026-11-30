import { Badge, Flex, Stack, Text } from "@chakra-ui/react"
import { Alert } from "@chakra-ui/react"
import { Group, Page } from "@/components/chrome"
import { unitTitle } from "@/lib/format"
import type { UiSnapshot, UiUnit } from "@/lib/types"

type UnitsProps = {
  snapshot: UiSnapshot
}

function UnitRow({ unit, divided }: { unit: UiUnit; divided: boolean }) {
  const detail = [unit.model, unit.mac, unit.firmware, unit.hardware]
    .map((part) => part.trim())
    .filter((part) => part !== "")
    .join(" · ")
  return (
    <Flex
      align="center"
      justify="space-between"
      gap="3"
      minH="12"
      ps={`${12 + unit.depth * 16}px`}
      pe="3"
      py="2"
      borderBottomWidth={divided ? "1px" : "0"}
      borderColor="border"
    >
      <Stack gap="0" minW="0">
        <Text fontWeight="medium" truncate>
          {unitTitle(unit.nickname, unit.main)}
        </Text>
        <Text fontSize="xs" color="fg.muted" truncate>
          {detail}
        </Text>
        {unit.ip.trim() !== "" ? (
          <Text fontSize="xs" color="fg.muted">
            {unit.ip}
          </Text>
        ) : null}
        {unit.signal.trim() !== "" ? (
          <Text fontSize="xs" color="fg.muted">
            {unit.signal}
          </Text>
        ) : null}
      </Stack>
      <Flex gap="1.5" flexShrink={0}>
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

export function Units({ snapshot }: UnitsProps) {
  const showSyncAlert =
    !snapshot.units_reported && snapshot.sync_summary.trim() !== ""
  const showEmptyMesh = snapshot.units_reported && snapshot.units.length === 0
  const showRows = snapshot.units_reported && snapshot.units.length > 0

  return (
    <Page title="Deco Units">
      <Stack gap="3">
        {showSyncAlert ? (
          <Alert.Root status="warning">
            <Alert.Indicator />
            <Alert.Content>
              <Alert.Description>{snapshot.sync_summary}</Alert.Description>
            </Alert.Content>
          </Alert.Root>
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
      </Stack>
    </Page>
  )
}
