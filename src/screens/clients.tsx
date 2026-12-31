import { Dynamic } from "@solidjs/web"
import { createEffect, createSignal, For, onSettled, Show } from "solid-js"
import type { UiBlockedClient } from "~/bindings/UiBlockedClient"
import type { UiClient } from "~/bindings/UiClient"
import type { ChosenClient } from "~/clients-state"
import { ChoiceList } from "~/components/choice-list"
import { Disclosure } from "~/components/disclosure"
import { SearchField, SelectField, SortControl } from "~/components/fields"
import { clientIcon } from "~/components/icons"
import {
  EmptyLine,
  EmptyState,
  Figure,
  Figures,
  NotReported,
  Rates,
  RouterText,
  Row,
  Sections,
  ValueRow,
  Values,
} from "~/components/parts"
import { SplitView } from "~/components/split-view"
import { Badge } from "~/components/ui/badge"
import { Button } from "~/components/ui/button"
import { canFilterByUnit, clientName, firstSort, NO_FILTER, SORTS, type SortKey, type Status, unitOf } from "~/lib/clients"
import { connLabel, isPrivateMac, kindLabel, rateLabel, unitTitle } from "~/lib/format"
import { clientKey } from "~/lib/overview"
import { unitKey } from "~/lib/units"
import { useDeco } from "~/state"

const NO_CLIENTS = "No clients reported by the unit."

export function Clients() {
  const deco = useDeco()
  const snap = deco.snapshot
  return (
    <Show when={snap().clients_reported} fallback={<NotReported />}>
      <Show
        when={snap().clients.length > 0 || snap().blocked_clients.length > 0}
        fallback={<EmptyLine text={NO_CLIENTS} />}
      >
        <SplitView label="Details" item={deco.clients.chosen()?.key} list={<List />} detail={<Detail />} />
      </Show>
    </Show>
  )
}

function List() {
  const deco = useDeco()
  const { groups, open, toggle, chosen } = deco.clients
  let list!: HTMLDivElement
  onSettled(() => list.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" }))
  const heading = () => (deco.phone() ? "" : "px-3")
  const nothing = () => groups().shown === 0 && groups().blocked.length === 0
  return (
    <div ref={list}>
      <Toolbar />
      <Show when={nothing()}>
        <div class={heading()}>
          <EmptyState
            title="No matching clients"
            text="Try another name, IP or MAC, or clear the filters."
            action="Clear filters"
            onAction={() => deco.clients.setFilter(NO_FILTER)}
          />
        </div>
      </Show>
      <Show when={deco.snapshot().clients.length === 0}>
        <div class={heading()}>
          <EmptyLine text={NO_CLIENTS} />
        </div>
      </Show>
      <For each={["online", "offline"] as const}>
        {(group) => (
          <div hidden={groups()[group].length === 0}>
            <Disclosure
              title={group === "online" ? "Online" : "Offline"}
              note={String(groups()[group].length)}
              open={open[group]()}
              onToggle={toggle[group]}
              class={heading()}
            >
              <ChoiceList
                label={group === "online" ? "Online clients" : "Offline clients"}
                items={groups()[group]}
                itemKey={clientKey}
                chosen={chosen()?.key}
              >
                {(client) => <ClientItem client={client()} />}
              </ChoiceList>
            </Disclosure>
          </div>
        )}
      </For>
      <Show when={groups().blocked.length > 0}>
        <Disclosure
          title="Blocked"
          note={String(groups().blocked.length)}
          open={open.blocked()}
          onToggle={toggle.blocked}
          class={heading()}
        >
          <ul aria-label="Blocked clients" class={heading()}>
            <For each={groups().blocked} keyed={false}>
              {(client) => <BlockedItem client={client()} />}
            </For>
          </ul>
        </Disclosure>
      </Show>
      <Show when={!deco.snapshot().blocked_clients_reported}>
        <p class={["py-2 text-[0.8125rem]/5 text-muted-foreground", heading()]}>Blocked: Not reported</p>
      </Show>
    </div>
  )
}

const STATUSES: { value: Status; label: string }[] = [
  { value: "all", label: "All statuses" },
  { value: "online", label: "Online" },
  { value: "offline", label: "Offline" },
]
const SORT_CHOICES = SORTS.map(({ key, label }) => ({ value: key, label }))

function Toolbar() {
  const deco = useDeco()
  const { filter, setFilter, sort, setSort, groups } = deco.clients
  const units = () => [
    { value: "", label: "All Decos" },
    ...deco.snapshot().units.filter((unit) => unit.mac).map((unit) => ({ value: unit.mac, label: unitTitle(unit.nickname, unit.main) })),
  ]
  const chosenUnit = () => unitOf(deco.snapshot(), filter().unit)?.mac ?? ""
  return (
    <div class={["grid grid-cols-[minmax(0,1fr)] gap-2 pb-2", !deco.phone() && "sticky top-0 z-10 bg-background px-3 pt-3"]}>
      <SearchField
        label="Filter clients"
        placeholder="Filter by name, IP, MAC, or type…"
        value={filter().text}
        onInput={(text) => setFilter({ text })}
      />
      <div class="flex gap-2">
        <Show when={canFilterByUnit(deco.snapshot())}>
          <SelectField
            label="Filter by Deco unit"
            choices={units()}
            value={chosenUnit()}
            onChange={(unit) => setFilter({ unit })}
            class="flex-1"
          />
        </Show>
        <SelectField
          label="Filter by status"
          choices={STATUSES}
          value={filter().status}
          onChange={(status) => setFilter({ status: status as Status })}
          class="flex-1"
        />
      </div>
      <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
        <Count text={`Showing ${groups().shown} of ${groups().total}`} />
        <SortControl
          choices={SORT_CHOICES}
          value={sort().key}
          descending={sort().descending}
          onChange={(key) => setSort(firstSort(key as SortKey))}
          onTurn={() => setSort({ ...sort(), descending: !sort().descending })}
        />
      </div>
    </div>
  )
}

/** Read out only after the user changed a filter and stopped typing. */
function Count(props: { text: string }) {
  const { filter } = useDeco().clients
  const [spoken, setSpoken] = createSignal("")
  createEffect(filter, (now, before) => {
    if (before === undefined || now === before) return
    const timer = setTimeout(() => setSpoken(props.text), 500)
    return () => clearTimeout(timer)
  })
  return (
    <>
      <p class="text-[0.8125rem]/5 text-muted-foreground tabular-nums">{props.text}</p>
      <p role="status" class="sr-only">
        {spoken()}
      </p>
    </>
  )
}

function ClientItem(props: { client: UiClient }) {
  const deco = useDeco()
  const online = () => props.client.online
  const where = () => {
    const unit = unitOf(deco.snapshot(), props.client.unit_mac)
    return [connLabel(props.client.interface), unit && unitTitle(unit.nickname, unit.main)].filter(Boolean).join(" · ")
  }
  /** At most two, the most important first. */
  const badges = () =>
    [
      props.client.internet_paused && (["Paused", "warn"] as const),
      !online() && (["Offline", "idle"] as const),
      props.client.enable_priority && (["Priority", "neutral"] as const),
    ]
      .filter((it) => it !== false)
      .slice(0, 2)
  return (
    <>
      <Dynamic component={clientIcon(props.client.kind)} class="mt-1 self-start text-muted-foreground" />
      <span class="min-h-14 min-w-0 flex-1 content-center">
        {/* Where only a few letters of the name would be left, the badges get a line of their own. */}
        <span class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
          <RouterText
            text={clientName(props.client)}
            class={`max-w-max min-w-0 flex-[1_1_5rem] font-medium group-aria-selected:font-semibold ${online() ? "" : "text-muted-foreground"}`}
          />
          <For each={badges()} keyed={false}>
            {(badge) => <Badge variant={badge()[1]}>{badge()[0]}</Badge>}
          </For>
        </span>
        <RouterText text={where() || "Not reported"} class="text-xs text-muted-foreground" />
        <RouterText text={props.client.ip || "Not reported"} class="text-xs text-muted-foreground" />
      </span>
      <Show when={online()}>
        <Rates down={props.client.down_kbps} up={props.client.up_kbps} />
      </Show>
    </>
  )
}

function BlockedItem(props: { client: UiBlockedClient }) {
  return (
    <li class="flex min-h-13 items-center gap-3 border-b border-border py-1.5 last:border-b-0">
      <Dynamic component={clientIcon(props.client.kind)} class="text-muted-foreground" />
      <span class="min-w-0 flex-1">
        <RouterText text={clientName(props.client)} class="font-medium" />
        <RouterText
          text={[kindLabel(props.client.kind), props.client.mac].filter(Boolean).join(" · ") || "Not reported"}
          class="text-xs text-muted-foreground"
        />
      </span>
      <Badge variant="danger">Blocked</Badge>
    </li>
  )
}

function Detail() {
  const deco = useDeco()
  const { chosen } = deco.clients
  return (
    <Show
      when={chosen()}
      fallback={
        <Show when={deco.place().item !== undefined}>
          <EmptyLine text="No longer reported by the Deco" />
        </Show>
      }
    >
      {(it) => <ClientDetail chosen={it()} />}
    </Show>
  )
}

function ClientDetail(props: { chosen: ChosenClient }) {
  const deco = useDeco()
  const client = () => props.chosen.client
  const unit = () => unitOf(deco.snapshot(), client().unit_mac)
  const rate = (kbps: number) => rateLabel(client().online ? kbps : -1)
  return (
    <Sections>
      <div>
        <h2 class="text-xl/7 font-semibold">
          <bdi class="block text-left wrap-anywhere">{clientName(client())}</bdi>
        </h2>
        <p class="text-muted-foreground">
          {[kindLabel(client().kind), client().online ? "Online" : "Offline"].filter(Boolean).join(" · ")}
        </p>
        <Show when={props.chosen.gone}>
          <p class="text-muted-foreground">No longer reported by the Deco</p>
        </Show>
      </div>
      <Figures>
        <Figure label="Download" value={rate(client().down_kbps)} />
        <Figure label="Upload" value={rate(client().up_kbps)} />
      </Figures>
      <Values title="Connection">
        <Row label="Deco">
          <Show when={unit()} fallback="Not reported">
            {(it) => (
              <Button
                variant="text"
                data-opener="unit"
                class="-my-0.5 min-w-0 shrink text-right wrap-anywhere whitespace-normal pointer-coarse:-my-3.5"
                onClick={() => deco.push({ screen: "units", item: unitKey(it()) })}
              >
                <bdi>{unitTitle(it().nickname, it().main)}</bdi>
              </Button>
            )}
          </Show>
        </Row>
        <ValueRow label="Link" value={connLabel(client().interface)} />
        <ValueRow label="IP address" value={client().ip} copy={client().ip} />
        <ValueRow
          label="MAC address"
          caption={isPrivateMac(client().mac) ? "Private MAC" : undefined}
          value={client().mac}
          copy={client().mac}
        />
      </Values>
      <Values title="Access">
        <ValueRow label="Internet access" value={client().internet_paused ? "Paused" : "Allowed"} />
        <ValueRow label="Priority" value={client().enable_priority ? "On" : "Off"} />
      </Values>
    </Sections>
  )
}
