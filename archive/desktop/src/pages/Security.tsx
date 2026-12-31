import { Badge, Flex, Stack, Text } from "@chakra-ui/react"
import { Group, GroupRow, Page, SyncStatus } from "@/components/chrome"
import { kindLabel } from "@/lib/format"
import type { UiBlockedClient, UiParentalProfile, UiSnapshot } from "@/lib/types"

type SecurityProps = {
  snapshot: UiSnapshot
  refreshing: boolean
  onRefresh: () => void
}

function shown(value: string): string {
  return value.trim() !== "" ? value : "Not reported"
}

function SectionHeading({ title, count }: { title: string; count?: number }) {
  return (
    <Flex align="center" gap="2" px="1">
      <Text
        fontSize="xs"
        fontWeight="semibold"
        color="fg.muted"
        textTransform="uppercase"
        letterSpacing="0.04em"
      >
        {title}
      </Text>
      {count !== undefined ? (
        <Badge variant="subtle" colorPalette="gray" size="xs">
          {count}
        </Badge>
      ) : null}
    </Flex>
  )
}

function ParentalProfileRow({
  profile,
  divided,
}: {
  profile: UiParentalProfile
  divided: boolean
}) {
  const metaParts: string[] = []
  if (profile.client_count > 0) {
    metaParts.push(
      profile.client_count === 1 ? "1 device" : `${profile.client_count} devices`,
    )
  }
  if (profile.filter_level.trim() !== "") {
    metaParts.push(`Filter: ${profile.filter_level}`)
  }
  const schedules: string[] = []
  if (profile.time_limits_enabled) schedules.push("Time limits")
  if (profile.bed_time_enabled) schedules.push("Bedtime")
  if (profile.off_time_enabled) schedules.push("Off time")
  if (schedules.length > 0) {
    metaParts.push(schedules.join(", "))
  }

  return (
    <Flex
      align="center"
      justify="space-between"
      gap="3"
      minH="40px"
      px="3"
      py="2"
      borderBottomWidth={divided ? "1px" : "0"}
      borderColor="border"
    >
      <Stack gap="0" minW="0">
        <Text fontWeight="medium" truncate>
          {profile.name.trim() || "Unnamed profile"}
        </Text>
        {metaParts.length > 0 ? (
          <Text fontSize="xs" color="fg.muted" truncate>
            {metaParts.join(" · ")}
          </Text>
        ) : null}
      </Stack>
      <Badge
        variant="subtle"
        colorPalette={profile.internet_blocked ? "orange" : "green"}
        size="xs"
        flexShrink={0}
      >
        {profile.internet_blocked ? "Paused" : "Active"}
      </Badge>
    </Flex>
  )
}

function ClientEntriesList({
  entries,
  badgeLabel,
  badgeColor,
}: {
  entries: UiBlockedClient[]
  badgeLabel: string
  badgeColor: "red" | "gray"
}) {
  return (
    <Group>
      {entries.map((entry, idx) => (
        <Flex
          key={entry.mac || `${entry.name}-${idx}`}
          align="center"
          justify="space-between"
          gap="3"
          minH="36px"
          px="3"
          py="1.5"
          borderBottomWidth={idx < entries.length - 1 ? "1px" : "0"}
          borderColor="border"
        >
          <Flex align="center" gap="2" minW="0">
            <Text truncate>{entry.name || entry.mac || "—"}</Text>
            {entry.kind ? (
              <Text fontSize="xs" color="fg.muted" flexShrink={0}>
                {kindLabel(entry.kind)}
              </Text>
            ) : null}
          </Flex>
          <Flex align="center" gap="2" flexShrink={0}>
            {entry.mac ? (
              <Text fontSize="xs" color="fg.muted" fontVariantNumeric="tabular-nums">
                {entry.mac}
              </Text>
            ) : null}
            <Badge variant="subtle" colorPalette={badgeColor} size="xs">
              {badgeLabel}
            </Badge>
          </Flex>
        </Flex>
      ))}
    </Group>
  )
}

export function Security({ snapshot, refreshing, onRefresh }: SecurityProps) {
  const syncStatus = (
    <SyncStatus
      pulledAtUnix={snapshot.pulled_at_unix}
      connected={snapshot.status === "connected"}
      refreshing={refreshing}
      onRefresh={onRefresh}
    />
  )

  return (
    <Page title="Security" trailing={syncStatus}>
      <Stack gap="4">
        <Stack gap="1.5">
          <SectionHeading title="Protection & Scanning" />
          <Group>
            <GroupRow label="HomeShield" value={shown(snapshot.homeshield)} />
            <GroupRow
              label="Network Quality"
              value={shown(snapshot.network_quality)}
            />
            <GroupRow
              label="Access Control"
              value={shown(snapshot.access_control)}
            />
            <GroupRow label="Family Time" value={shown(snapshot.family_time)} />
            <GroupRow
              label="Family Care"
              value={shown(snapshot.family_care)}
              divided={false}
            />
          </Group>
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="Parental Control Profiles"
            count={
              snapshot.parental_reported
                ? snapshot.parental_profiles.length
                : undefined
            }
          />
          {!snapshot.parental_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.parental_profiles.length === 0 ? (
            <Group>
              <GroupRow
                label="Status"
                value="No parental control profiles"
                divided={false}
              />
            </Group>
          ) : (
            <Group>
              {snapshot.parental_profiles.map((profile, idx) => (
                <ParentalProfileRow
                  key={`${profile.name}-${idx}`}
                  profile={profile}
                  divided={idx < snapshot.parental_profiles.length - 1}
                />
              ))}
            </Group>
          )}
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="Access Control List"
            count={
              snapshot.access_control_list_reported
                ? snapshot.access_control_list.length
                : undefined
            }
          />
          {!snapshot.access_control_list_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.access_control_list.length === 0 ? (
            <Group>
              <GroupRow
                label="Status"
                value="No access control entries"
                divided={false}
              />
            </Group>
          ) : (
            <ClientEntriesList
              entries={snapshot.access_control_list}
              badgeLabel="Listed"
              badgeColor="gray"
            />
          )}
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="Blocked Clients"
            count={
              snapshot.blocked_clients_reported
                ? snapshot.blocked_clients.length
                : undefined
            }
          />
          {!snapshot.blocked_clients_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.blocked_clients.length === 0 ? (
            <Group>
              <GroupRow label="Status" value="No blocked clients" divided={false} />
            </Group>
          ) : (
            <ClientEntriesList
              entries={snapshot.blocked_clients}
              badgeLabel="Blocked"
              badgeColor="red"
            />
          )}
        </Stack>
      </Stack>
    </Page>
  )
}
