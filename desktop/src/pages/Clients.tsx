import { useState } from "react"
import { Button, Table, Text } from "@chakra-ui/react"
import { Page } from "@/components/chrome"
import { LuArrowDown, LuArrowUp } from "react-icons/lu"
import { connLabel, kindLabel, rateLabel } from "@/lib/format"
import type { UiClient, UiSnapshot } from "@/lib/types"

type ClientsProps = {
  snapshot: UiSnapshot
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

export function Clients({ snapshot }: ClientsProps) {
  const [sortKey, setSortKey] = useState<SortKey>("name")
  const [ascending, setAscending] = useState(true)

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
      <Page title="Clients">
        <Text color="fg.muted">Not reported</Text>
      </Page>
    )
  }

  if (snapshot.clients.length === 0) {
    return (
      <Page title="Clients">
        <Text>No clients reported by the unit.</Text>
      </Page>
    )
  }

  const rows = [...snapshot.clients].sort((a, b) => {
    const order = compare(a, b, sortKey)
    return ascending ? order : -order
  })

  return (
    <Page title="Clients">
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
                      {client.name.trim() || client.mac || "—"}
                    </Table.Cell>
                    <Table.Cell ps="3" pe="3">{kindLabel(client.kind)}</Table.Cell>
                    <Table.Cell ps="3" pe="3">{connLabel(client.interface)}</Table.Cell>
                    <Table.Cell ps="3" pe="3">{client.ip || "—"}</Table.Cell>
                    <Table.Cell ps="3" pe="3">{client.mac || "—"}</Table.Cell>
                    <Table.Cell ps="3" pe="3">{rateLabel(client.down_kbps)}</Table.Cell>
                    <Table.Cell ps="3" pe="3">{rateLabel(client.up_kbps)}</Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
      </Table.ScrollArea>
    </Page>
  )
}
