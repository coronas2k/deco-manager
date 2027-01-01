import { createMemo, For, Show } from "solid-js"
import { ClientRow } from "~/old/components/client-row"
import { MeshMap } from "~/old/components/mesh-map"
import { Metric, SectionHeading, StatusDot, ValueRow } from "~/old/components/parts"
import { Button } from "~/old/components/ui/button"
import { unitOf } from "~/lib/clients"
import { resourceLabel, speedTestLabel, unitTitle } from "~/lib/format"
import { isAccessPoint, modeLabel } from "~/lib/mode"
import { busiestFirst, clientKey, mainRates, summary, verdict } from "~/lib/overview"
import { useDeco } from "~/old/state"

export function Overview() {
  return (
    <div class="grid max-w-[75rem] gap-6 wide:grid-cols-[minmax(0,1fr)_clamp(340px,38%,440px)] wide:grid-rows-[auto_1fr] wide:gap-x-12 wide:gap-y-8">
      <Summary />
      <OnlineClients />
      <Details />
    </div>
  )
}

function Summary() {
  const deco = useDeco()
  const snap = deco.snapshot
  const answer = () => verdict(snap(), deco.view())
  const rates = () => mainRates(snap())
  return (
    <section aria-label="Summary" class="min-w-0">
      <div class="flex gap-3">
        <StatusDot tone={answer().tone} class="mt-[0.4375rem] size-2.5" />
        <div class="min-w-0">
          <p class="text-heading font-semibold">{answer().text}</p>
          <p class="text-muted-foreground">{summary(snap()).join(" · ")}</p>
        </div>
      </div>
      <div class="mt-6 flex flex-wrap items-end gap-x-12 gap-y-2 border-b border-border pb-4">
        <dl class="flex flex-wrap gap-x-12 gap-y-2">
          <Metric label="Download" kbps={rates().down} />
          <Metric label="Upload" kbps={rates().up} />
        </dl>
        <p class="pb-1 text-caption text-muted-foreground">
          {deco.view().outdated ? `Main Deco, at ${deco.view().time}` : "Main Deco, now"}
        </p>
      </div>
      <Show when={snap().units_reported} fallback={<p class="py-4 text-muted-foreground">Not reported</p>}>
        <MeshMap snapshot={snap()} onUnit={(unit) => deco.push({ screen: "units", item: unit.mac })} />
      </Show>
      <Show when={!isAccessPoint(snap())}>
        <dl class="border-y border-border">
          <ValueRow label="Internet address" value={snap().wan} />
        </dl>
      </Show>
    </section>
  )
}

function OnlineClients() {
  const deco = useDeco()
  const order = createMemo<string[]>((previous) => busiestFirst(deco.snapshot().clients, previous))
  const rows = createMemo(() => {
    const byKey = new Map(deco.snapshot().clients.map((client) => [clientKey(client), client]))
    return order()
      .slice(0, deco.wide() ? 10 : 5)
      .flatMap((key) => byKey.get(key) ?? [])
  })
  const unitName = (mac: string) => {
    const unit = unitOf(deco.snapshot(), mac)
    return unit ? unitTitle(unit.nickname, unit.main) : ""
  }
  const reported = () => deco.snapshot().clients_reported
  return (
    <section class="min-w-0 wide:col-start-2 wide:row-span-2 wide:row-start-1">
      <SectionHeading
        title="Online clients"
        count={reported() ? order().length : undefined}
        action={
          <Button variant="text" data-opener="all-clients" onClick={() => deco.push({ screen: "clients" })}>
            All clients
          </Button>
        }
      />
      <Show when={rows().length > 0} fallback={<p class="py-3 text-muted-foreground">{reported() ? "No clients are online." : "Not reported"}</p>}>
        <ul>
          <For each={rows()} keyed={clientKey}>
            {(client) => (
              <ClientRow
                client={client()}
                unitName={unitName(client().unit_mac)}
                onOpen={() => deco.push({ screen: "clients", item: clientKey(client()) })}
              />
            )}
          </For>
        </ul>
      </Show>
    </section>
  )
}

function Details() {
  const snap = useDeco().snapshot
  return (
    <section class="min-w-0">
      <SectionHeading title="Details" />
      <dl>
        <ValueRow label="Network" value={snap().network_name} />
        <ValueRow
          label="Mode"
          caption={isAccessPoint(snap()) ? "Your main router does the routing" : undefined}
          value={modeLabel(snap())}
        />
        <ValueRow label="Main Wi-Fi" value={snap().ssid} />
        <ValueRow label="CPU / RAM" caption="Main Deco" value={resourceLabel(snap().cpu, snap().mem)} />
        <ValueRow
          label="Last speed test"
          value={speedTestLabel(snap().speed_down, snap().speed_up, snap().speed_when_unix)}
        />
      </dl>
    </section>
  )
}
