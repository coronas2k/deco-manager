import type { UiDhcpLease } from "~/bindings/UiDhcpLease"
import type { UiPortForward } from "~/bindings/UiPortForward"
import type { UiReservation } from "~/bindings/UiReservation"
import type { UiStaticRoute } from "~/bindings/UiStaticRoute"
import { type Column, DataTable } from "~/components/data-table"
import { ValueRow, Values } from "~/components/parts"
import { SettingRow } from "~/components/setting-row"
import { ruleLabel } from "~/lib/information"
import { useDeco } from "~/state"

const RESERVATIONS: Column<UiReservation>[] = [
  { title: "Name", text: (it) => it.name, wraps: true },
  { title: "IP", text: (it) => it.ip },
  { title: "MAC", text: (it) => it.mac },
]

const LEASES: Column<UiDhcpLease>[] = [...RESERVATIONS, { title: "Lease", text: (it) => it.lease_time }]

const FORWARDING: Column<UiPortForward>[] = [
  { title: "Service", text: (it) => it.name, wraps: true },
  { title: "Protocol", text: (it) => it.protocol },
  { title: "External", text: (it) => it.external_port },
  { title: "Internal", text: (it) => [it.internal_ip, it.internal_port].filter(Boolean).join(":") },
  { title: "Status", text: (it) => ruleLabel(it.enabled) },
]

const ROUTES: Column<UiStaticRoute>[] = [
  { title: "Name", text: (it) => it.name, wraps: true },
  { title: "Network", text: (it) => [it.network, it.mask].filter(Boolean).join(" / ") },
  { title: "Gateway", text: (it) => it.gateway },
  { title: "Interface", text: (it) => it.interface },
  { title: "Status", text: (it) => ruleLabel(it.enabled) },
]

export function LocalNetwork() {
  const snap = useDeco().snapshot
  return (
    <div class="grid grid-cols-[minmax(0,1fr)] gap-6 wide:gap-8">
      <div class="max-w-[44rem]">
        <Values title="Router">
          <ValueRow label="LAN IP" value={snap().lan_config || snap().lan} />
          <ValueRow label="DHCP Pool" value={snap().dhcp_pool} />
          <SettingRow setting="upnp" value={snap().upnp} />
          <SettingRow setting="sip_alg" value={snap().sip_alg} />
        </Values>
      </div>
      <DataTable
        title="DHCP leases"
        columns={LEASES}
        rows={snap().dhcp_leases}
        reported={snap().dhcp_leases_reported}
        empty="No active DHCP leases"
      />
      <DataTable
        title="DHCP reservations"
        columns={RESERVATIONS}
        rows={snap().reservations}
        reported={snap().reservations_reported}
        empty="No address reservations"
      />
      <DataTable
        title="Port forwarding"
        columns={FORWARDING}
        rows={snap().port_forwarding}
        reported={snap().port_forwarding_reported}
        empty="No port forwarding rules"
      />
      <DataTable
        title="Static routes"
        columns={ROUTES}
        rows={snap().static_routes}
        reported={snap().static_routes_reported}
        empty="No static routes"
      />
    </div>
  )
}
