import { useEffect, useState } from "react"
import {
  Badge,
  Button,
  Flex,
  Input,
  NativeSelect,
  Stack,
  Table,
  Text,
} from "@chakra-ui/react"
import { Group, Page, SyncStatus } from "@/components/chrome"
import { LuArrowDown, LuArrowUp } from "react-icons/lu"
import { connLabel, isPrivateMac, kindLabel, rateLabel, unitTitle } from "@/lib/format"
import type { UiClient, UiSnapshot } from "@/lib/types"

type ClientsProps = {
  snapshot: UiSnapshot
  refreshing: boolean
  onRefresh: () => void
}

type SortKey = "name" | "kind" | "interface" | "ip" | "mac" | "down" | "up"

const COLUMNS: { key: SortKey; label: string }[] = [
  { key: "name", label: "Name" },
  { key: "kind", label: "Type" },
  { key: "interface", label: "Connection" },
  { key: "ip", label: "IP" },
  { key: "mac", label: "MAC" },
  { key: "down", label: "Down" },
  { key: "up", label: "Up" },
]

function ipValue(ip: string): number {
  const parts = ip.split(".").map((part) => Number(part))
  if (parts.length !== 4 || parts.some((n) => !Number.isInteger(n) || n < 0 || n > 255)) {
    return Number.POSITIVE_INFINITY
  }
  return parts.reduce((total, n) => total * 256 + n, 0)
}

function sortValue(client: UiClient, key: SortKey): string | number {
  switch (key) {
    case "name":
      return (client.name.trim() || client.mac).toLocaleLowerCase()
    case "kind":
      return client.kind.toLocaleLowerCase()
    case "interface":
      return connLabel(client.interface).toLocaleLowerCase()
    case "ip":
      return ipValue(client.ip)
    case "mac":
      return client.mac.toLocaleLowerCase()
    case "down":
      return client.down_kbps
    case "up":
      return client.up_kbps
  }
}

function compare(a: UiClient, b: UiClient, key: SortKey): number {
  const left = sortValue(a, key)
  const right = sortValue(b, key)
  if (typeof left === "number" && typeof right === "number") return left - right
  return String(left).localeCompare(String(right))
}

function matchesQuery(client: UiClient, query: string): boolean {
  if (!query) return true
  const fields = [
    client.name,
    client.ip,
    client.mac,
    kindLabel(client.kind),
    connLabel(client.interface),
  ]
  return fields.some((field) => field.toLocaleLowerCase().includes(query))
}

function BlockedClientsSection({ snapshot }: { snapshot: UiSnapshot }) {
  if (!snapshot.blocked_clients_reported || snapshot.blocked_clients.length === 0) {
    return null
  }
  return (
    <Stack gap="1.5">
      <Flex align="center" gap="2" px="1">
        <Text
          fontSize="xs"
          fontWeight="semibold"
          color="fg.muted"
          textTransform="uppercase"
          letterSpacing="0.04em"
        >
          Blocked Clients
        </Text>
        <Badge variant="subtle" colorPalette="red" size="xs">
          {snapshot.blocked_clients.length}
        </Badge>
      </Flex>
      <Group>
        {snapshot.blocked_clients.map((blocked, idx) => (
          <Flex
            key={blocked.mac || `${blocked.name}-${idx}`}
            align="center"
            justify="space-between"
            gap="3"
            minH="36px"
            px="3"
            py="1.5"
            borderBottomWidth={idx < snapshot.blocked_clients.length - 1 ? "1px" : "0"}
            borderColor="border"
          >
            <Flex align="center" gap="2" minW="0">
              <Text truncate>{blocked.name || blocked.mac || "—"}</Text>
              {blocked.kind ? (
                <Text fontSize="xs" color="fg.muted" flexShrink={0}>
                  {kindLabel(blocked.kind)}
                </Text>
              ) : null}
            </Flex>
            <Flex align="center" gap="2" flexShrink={0}>
              {blocked.mac ? (
                <Text fontSize="xs" color="fg.muted" fontVariantNumeric="tabular-nums">
                  {blocked.mac}
                </Text>
              ) : null}
              <Badge variant="subtle" colorPalette="red" size="xs">
                Blocked
              </Badge>
            </Flex>
          </Flex>
        ))}
      </Group>
    </Stack>
  )
}

export function Clients({ snapshot, refreshing, onRefresh }: ClientsProps) {
  const [sortKey, setSortKey] = useState<SortKey>("name")
  const [ascending, setAscending] = useState(true)
  const [query, setQuery] = useState("")
  const [unitFilter, setUnitFilter] = useState("")
  const [statusFilter, setStatusFilter] = useState<"all" | "online" | "offline">("all")

  const selectableUnits = snapshot.units.filter((u) => u.mac.trim() !== "")
  const unitNameByMac = new Map(
    selectableUnits.map((u) => [
      u.mac.trim().toLocaleLowerCase(),
      unitTitle(u.nickname, u.main),
    ]),
  )
  const normalizedUnitFilter = unitFilter.trim().toLocaleLowerCase()
  const matchedUnit =
    normalizedUnitFilter !== ""
      ? selectableUnits.find(
          (u) => u.mac.trim().toLocaleLowerCase() === normalizedUnitFilter,
        )
      : undefined

  useEffect(() => {
    if (unitFilter !== "" && !matchedUnit) {
      setUnitFilter("")
    }
  }, [unitFilter, matchedUnit])

  const syncStatus = (
    <SyncStatus
      pulledAtUnix={snapshot.pulled_at_unix}
      connected={snapshot.status === "connected"}
      refreshing={refreshing}
      onRefresh={onRefresh}
    />
  )

  function chooseSort(key: SortKey) {
    if (key === sortKey) {
      setAscending((current) => !current)
      return
    }
    setSortKey(key)
    setAscending(true)
  }

  if (!snapshot.clients_reported) {
    return (
      <Page title="Clients" trailing={syncStatus}>
        <Text color="fg.muted">Not reported</Text>
      </Page>
    )
  }

  if (snapshot.clients.length === 0) {
    return (
      <Page title="Clients" trailing={syncStatus}>
        <Stack gap="3">
          <Text>No clients reported by the unit.</Text>
          <BlockedClientsSection snapshot={snapshot} />
        </Stack>
      </Page>
    )
  }

  const hasClientUnitMac = snapshot.clients.some((c) => c.unit_mac.trim() !== "")
  const showUnitSelect = selectableUnits.length > 1 && hasClientUnitMac
  const effectiveUnitFilter = showUnitSelect && matchedUnit ? matchedUnit.mac : ""
  const hasOfflineClients = snapshot.clients.some((c) => !c.online)
  const effectiveStatusFilter = hasOfflineClients ? statusFilter : "all"

  const trimmedQuery = query.trim().toLocaleLowerCase()
  const isFiltered =
    trimmedQuery !== "" ||
    effectiveUnitFilter !== "" ||
    effectiveStatusFilter !== "all"

  const rows = snapshot.clients
    .filter((client) => {
      if (effectiveStatusFilter === "online" && !client.online) return false
      if (effectiveStatusFilter === "offline" && client.online) return false
      if (
        effectiveUnitFilter !== "" &&
        client.unit_mac.trim().toLocaleLowerCase() !==
          effectiveUnitFilter.trim().toLocaleLowerCase()
      ) {
        return false
      }
      return matchesQuery(client, trimmedQuery)
    })
    .sort((a, b) => {
      const order = compare(a, b, sortKey)
      return ascending ? order : -order
    })

  return (
    <Page title="Clients" trailing={syncStatus}>
      <Stack gap="3">
        <Flex align="center" gap="2" wrap="wrap">
          <Input
            size="sm"
            flex="1"
            minW="200px"
            placeholder="Filter by name, IP, MAC, or type…"
            aria-label="Filter clients"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          {showUnitSelect ? (
            <NativeSelect.Root size="sm" w="auto" minW="160px" maxW="240px">
              <NativeSelect.Field
                aria-label="Filter by Deco unit"
                value={effectiveUnitFilter}
                onChange={(e) => setUnitFilter(e.target.value)}
              >
                <option value="">All Deco units</option>
                {selectableUnits.map((unit) => (
                  <option key={unit.mac} value={unit.mac}>
                    {unitTitle(unit.nickname, unit.main)}
                  </option>
                ))}
              </NativeSelect.Field>
              <NativeSelect.Indicator />
            </NativeSelect.Root>
          ) : null}
          {hasOfflineClients ? (
            <NativeSelect.Root size="sm" w="auto" minW="120px">
              <NativeSelect.Field
                aria-label="Filter by status"
                value={effectiveStatusFilter}
                onChange={(e) =>
                  setStatusFilter(e.target.value as "all" | "online" | "offline")
                }
              >
                <option value="all">All statuses</option>
                <option value="online">Online</option>
                <option value="offline">Offline</option>
              </NativeSelect.Field>
              <NativeSelect.Indicator />
            </NativeSelect.Root>
          ) : null}
          {isFiltered ? (
            <Text
              fontSize="xs"
              color="fg.muted"
              whiteSpace="nowrap"
              fontVariantNumeric="tabular-nums"
            >
              Showing {rows.length} of {snapshot.clients.length}
            </Text>
          ) : null}
        </Flex>

        {rows.length === 0 ? (
          <Text color="fg.muted">No matching clients.</Text>
        ) : (
          <Table.ScrollArea
            borderWidth="1px"
            borderColor="border"
            borderRadius="10px"
            bg="bg.panel"
          >
            <Table.Root size="sm" interactive>
              <Table.Header position="sticky" top="0" bg="bg.panel" zIndex="1">
                <Table.Row>
                  {COLUMNS.map((column) => {
                    const active = sortKey === column.key
                    return (
                      <Table.ColumnHeader
                        key={column.key}
                        ps="3"
                        pe="3"
                        aria-sort={
                          active
                            ? ascending
                              ? "ascending"
                              : "descending"
                            : "none"
                        }
                      >
                        <Button
                          variant="ghost"
                          size="xs"
                          h="auto"
                          px="0"
                          fontWeight="medium"
                          color="fg.muted"
                          onClick={() => chooseSort(column.key)}
                        >
                          {column.label}
                          {active ? (
                            ascending ? (
                              <LuArrowUp size={12} />
                            ) : (
                              <LuArrowDown size={12} />
                            )
                          ) : null}
                        </Button>
                      </Table.ColumnHeader>
                    )
                  })}
                </Table.Row>
              </Table.Header>
              <Table.Body>
                {rows.map((client) => (
                  <Table.Row key={client.mac || `${client.ip}-${client.name}`}>
                    <Table.Cell ps="3" pe="3">
                      <Flex align="center" gap="1.5" wrap="wrap">
                        <Text>{client.name.trim() || client.mac || "—"}</Text>
                        {client.enable_priority ? (
                          <Badge variant="subtle" colorPalette="cyan" size="xs">
                            Priority
                          </Badge>
                        ) : null}
                        {client.internet_paused ? (
                          <Badge variant="subtle" colorPalette="orange" size="xs">
                            Paused
                          </Badge>
                        ) : null}
                        {isPrivateMac(client.mac) ? (
                          <Badge variant="subtle" colorPalette="purple" size="xs">
                            Private MAC
                          </Badge>
                        ) : null}
                        {!client.online ? (
                          <Badge variant="subtle" colorPalette="gray" size="xs">
                            Offline
                          </Badge>
                        ) : null}
                      </Flex>
                    </Table.Cell>
                    <Table.Cell ps="3" pe="3">{kindLabel(client.kind)}</Table.Cell>
                    <Table.Cell ps="3" pe="3">
                      {(() => {
                        const unitName = unitNameByMac.get(
                          client.unit_mac.trim().toLocaleLowerCase(),
                        )
                        const conn = connLabel(client.interface)
                        return unitName ? `${conn} · ${unitName}` : conn
                      })()}
                    </Table.Cell>
                    <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                      {client.ip || "—"}
                    </Table.Cell>
                    <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                      {client.mac || "—"}
                    </Table.Cell>
                    <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                      {rateLabel(client.down_kbps)}
                    </Table.Cell>
                    <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                      {rateLabel(client.up_kbps)}
                    </Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
          </Table.ScrollArea>
        )}

        <BlockedClientsSection snapshot={snapshot} />
      </Stack>
    </Page>
  )
}
