import { Badge, Flex, Stack, Table, Text } from "@chakra-ui/react"
import { Group, GroupRow, Page, SyncStatus } from "@/components/chrome"
import type { UiSnapshot } from "@/lib/types"

type NetworkProps = {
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
      <Text fontSize="xs" fontWeight="semibold" color="fg.muted" textTransform="uppercase" letterSpacing="0.04em">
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

export function Network({ snapshot, refreshing, onRefresh }: NetworkProps) {
  const syncStatus = (
    <SyncStatus
      pulledAtUnix={snapshot.pulled_at_unix}
      connected={snapshot.status === "connected"}
      refreshing={refreshing}
      onRefresh={onRefresh}
    />
  )

  return (
    <Page title="Network" trailing={syncStatus}>
      <Stack gap="4">
        <Stack gap="1.5">
          <SectionHeading title="Services & Protocols" />
          <Group>
            <GroupRow label="IPv6" value={shown(snapshot.ipv6)} />
            <GroupRow label="Secure DNS (DoH)" value={shown(snapshot.doh)} />
            <GroupRow label="UPnP" value={shown(snapshot.upnp)} />
            <GroupRow label="SIP ALG" value={shown(snapshot.sip_alg)} />
            <GroupRow label="IPTV / VLAN" value={shown(snapshot.iptv_vlan)} />
            <GroupRow label="Fixed WAN Port" value={shown(snapshot.fixed_wan_port)} />
            <GroupRow label="MAC Clone" value={shown(snapshot.mac_clone)} />
            <GroupRow label="DDNS" value={shown(snapshot.ddns)} divided={false} />
          </Group>
        </Stack>

        <Stack gap="1.5">
          <SectionHeading title="LAN & DHCP Server" />
          <Group>
            <GroupRow
              label="LAN IP"
              value={shown(snapshot.lan_config || snapshot.lan)}
            />
            <GroupRow
              label="DHCP Pool"
              value={shown(snapshot.dhcp_pool)}
              divided={false}
            />
          </Group>
        </Stack>

        <Stack gap="1.5">
          <SectionHeading title="VPN, Backup & QoS" />
          <Group>
            <GroupRow label="VPN Client" value={shown(snapshot.vpn_client)} />
            <GroupRow
              label="Internet Backup"
              value={shown(snapshot.internet_backup)}
            />
            <GroupRow
              label="DPI / AI-QoS"
              value={shown(snapshot.dpi_qos)}
              divided={false}
            />
          </Group>
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="DHCP Leases"
            count={snapshot.dhcp_leases_reported ? snapshot.dhcp_leases.length : undefined}
          />
          {!snapshot.dhcp_leases_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.dhcp_leases.length === 0 ? (
            <Group>
              <GroupRow label="Status" value="No active DHCP leases" divided={false} />
            </Group>
          ) : (
            <Table.ScrollArea
              borderWidth="1px"
              borderColor="border"
              borderRadius="10px"
              bg="bg.panel"
            >
              <Table.Root size="sm">
                <Table.Header>
                  <Table.Row>
                    <Table.ColumnHeader ps="3" pe="3">Name</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">IP</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">MAC</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Lease</Table.ColumnHeader>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {snapshot.dhcp_leases.map((lease, idx) => (
                    <Table.Row key={`${lease.mac}-${lease.ip}-${idx}`}>
                      <Table.Cell ps="3" pe="3">{lease.name || "—"}</Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {lease.ip || "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {lease.mac || "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {lease.lease_time || "—"}
                      </Table.Cell>
                    </Table.Row>
                  ))}
                </Table.Body>
              </Table.Root>
            </Table.ScrollArea>
          )}
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="DHCP Reservations"
            count={snapshot.reservations_reported ? snapshot.reservations.length : undefined}
          />
          {!snapshot.reservations_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.reservations.length === 0 ? (
            <Group>
              <GroupRow label="Status" value="No address reservations" divided={false} />
            </Group>
          ) : (
            <Table.ScrollArea
              borderWidth="1px"
              borderColor="border"
              borderRadius="10px"
              bg="bg.panel"
            >
              <Table.Root size="sm">
                <Table.Header>
                  <Table.Row>
                    <Table.ColumnHeader ps="3" pe="3">Name</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">IP</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">MAC</Table.ColumnHeader>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {snapshot.reservations.map((res, idx) => (
                    <Table.Row key={`${res.mac}-${res.ip}-${idx}`}>
                      <Table.Cell ps="3" pe="3">{res.name || "—"}</Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {res.ip || "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {res.mac || "—"}
                      </Table.Cell>
                    </Table.Row>
                  ))}
                </Table.Body>
              </Table.Root>
            </Table.ScrollArea>
          )}
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="Port Forwarding"
            count={snapshot.port_forwarding_reported ? snapshot.port_forwarding.length : undefined}
          />
          {!snapshot.port_forwarding_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.port_forwarding.length === 0 ? (
            <Group>
              <GroupRow label="Status" value="No port forwarding rules" divided={false} />
            </Group>
          ) : (
            <Table.ScrollArea
              borderWidth="1px"
              borderColor="border"
              borderRadius="10px"
              bg="bg.panel"
            >
              <Table.Root size="sm">
                <Table.Header>
                  <Table.Row>
                    <Table.ColumnHeader ps="3" pe="3">Service</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Protocol</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">External</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Internal</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Status</Table.ColumnHeader>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {snapshot.port_forwarding.map((rule, idx) => (
                    <Table.Row key={`${rule.name}-${rule.external_port}-${idx}`}>
                      <Table.Cell ps="3" pe="3">{rule.name || "—"}</Table.Cell>
                      <Table.Cell ps="3" pe="3">{rule.protocol || "—"}</Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {rule.external_port || "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {rule.internal_ip
                          ? rule.internal_port
                            ? `${rule.internal_ip}:${rule.internal_port}`
                            : rule.internal_ip
                          : "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3">
                        {rule.enabled === null ? (
                          "—"
                        ) : (
                          <Badge
                            variant="subtle"
                            colorPalette={rule.enabled ? "green" : "gray"}
                            size="xs"
                          >
                            {rule.enabled ? "Enabled" : "Disabled"}
                          </Badge>
                        )}
                      </Table.Cell>
                    </Table.Row>
                  ))}
                </Table.Body>
              </Table.Root>
            </Table.ScrollArea>
          )}
        </Stack>

        <Stack gap="1.5">
          <SectionHeading
            title="Static Routes"
            count={snapshot.static_routes_reported ? snapshot.static_routes.length : undefined}
          />
          {!snapshot.static_routes_reported ? (
            <Group>
              <GroupRow label="Status" value="Not reported" divided={false} />
            </Group>
          ) : snapshot.static_routes.length === 0 ? (
            <Group>
              <GroupRow label="Status" value="No static routes" divided={false} />
            </Group>
          ) : (
            <Table.ScrollArea
              borderWidth="1px"
              borderColor="border"
              borderRadius="10px"
              bg="bg.panel"
            >
              <Table.Root size="sm">
                <Table.Header>
                  <Table.Row>
                    <Table.ColumnHeader ps="3" pe="3">Name</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Network</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Gateway</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Interface</Table.ColumnHeader>
                    <Table.ColumnHeader ps="3" pe="3">Status</Table.ColumnHeader>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {snapshot.static_routes.map((route, idx) => (
                    <Table.Row key={`${route.network}-${route.gateway}-${idx}`}>
                      <Table.Cell ps="3" pe="3">{route.name || "—"}</Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {route.network
                          ? route.mask
                            ? `${route.network} / ${route.mask}`
                            : route.network
                          : "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3" fontVariantNumeric="tabular-nums">
                        {route.gateway || "—"}
                      </Table.Cell>
                      <Table.Cell ps="3" pe="3">{route.interface || "—"}</Table.Cell>
                      <Table.Cell ps="3" pe="3">
                        {route.enabled === null ? (
                          "—"
                        ) : (
                          <Badge
                            variant="subtle"
                            colorPalette={route.enabled ? "green" : "gray"}
                            size="xs"
                          >
                            {route.enabled ? "Enabled" : "Disabled"}
                          </Badge>
                        )}
                      </Table.Cell>
                    </Table.Row>
                  ))}
                </Table.Body>
              </Table.Root>
            </Table.ScrollArea>
          )}
        </Stack>
      </Stack>
    </Page>
  )
}
