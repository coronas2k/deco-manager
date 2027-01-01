import { createEffect, createMemo, createSignal, flush, For, Match, Show, Switch } from "solid-js"
import { deviceIcon, IconChevronDown, IconSort, IconSortDown, IconSortUp } from "~/components/icons"
import { NOT_REPORTED } from "~/components/parts"
import { PillMenu } from "~/components/pill-menu"
import { Button } from "~/components/ui/button"
import { DropdownMenuCheckboxItem, DropdownMenuRadioGroup, DropdownMenuRadioItem } from "~/components/ui/dropdown-menu"
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from "~/components/ui/table"
import { clientName } from "~/lib/clients"
import {
  behindCount,
  COLUMNS,
  descending,
  type Device,
  type Filter,
  filterMenus,
  nextOrder,
  type Order,
  passes,
  type SortKey,
} from "~/lib/device-table"
import { openerOf, useDeco } from "~/state"

/** A line of the table: a device, or the count that stands for the offline ones. */
type Line = { key: string; device: Device | null }

const labelOf = (key: SortKey) => COLUMNS.find((it) => it.key === key)!.label

export function Devices() {
  const deco = useDeco()
  const { all, occasion, filters, filtered, sort } = deco.devices
  // Made with the page, so the rows are sorted whenever it opens.
  const order = createMemo<Order>((before) => nextOrder(before, all(), occasion()))
  const rows = createMemo(() => {
    const byKey = new Map(all().map((it) => [it.key, it]))
    return order()
      .keys.map((key) => byKey.get(key))
      .filter((it): it is Device => it !== undefined && passes(it, filters()))
  })

  const folded = createMemo(() => behindCount(rows(), filters()))
  const lines = createMemo((): Line[] => {
    const all = rows().map((device): Line => ({ key: `device:${device.key}`, device }))
    if (folded() === 0) return all
    const isOnline = (it: Line) => it.device!.client.online
    const offline = deco.devices.offlineOpen() ? all.filter((it) => !isOnline(it)) : []
    return [...all.filter(isOnline), { key: "count", device: null }, ...offline]
  })

  let heading!: HTMLHeadingElement
  let body: HTMLTableSectionElement | undefined
  // A row that moves to another place in the page loses the focus.
  createEffect(
    () => {
      lines()
      const focused = document.activeElement
      return { row: body?.contains(focused) ? (focused as HTMLElement) : undefined }
    },
    ({ row }) => {
      if (!row || row === document.activeElement) return
      ;(row.isConnected ? row : heading).focus({ preventScroll: true })
    },
  )
  const clear = () => {
    deco.devices.clearFilters()
    flush()
    // The button that was pressed is gone now.
    heading.focus({ preventScroll: true })
  }

  const count = () => `${rows().length} of ${all().length} ${all().length === 1 ? "device" : "devices"}`
  // Read out after the user has changed a filter, not when a refresh changes the number.
  const [spoken, setSpoken] = createSignal("")
  createEffect(filters, () => void setSpoken(filtered() ? count() : ""), { defer: true })

  return (
    <div class="page">
      <div class="devices-head">
        <div>
          <h1 ref={heading} tabindex="-1">
            Devices
          </h1>
          <p role="status" class="sr-only">
            {spoken()}
          </p>
          <Show when={all().length > 0}>
            <p class="devices-count muted">
              <Show
                when={filtered()}
                fallback={`${all().filter((it) => it.client.online).length} of ${all().length} ${deco.past() ? "were " : ""}online`}
              >
                {count()}
                <Button
                  variant="text"
                  class="-my-0.5 phone:min-h-0 pointer-coarse:relative pointer-coarse:min-h-0 pointer-coarse:after:absolute pointer-coarse:after:-inset-x-1.5 pointer-coarse:after:-top-5 pointer-coarse:after:-bottom-1.75 tablet:after:-bottom-2.25"
                  onClick={clear}
                >
                  <span>
                    Clear<span class="max-[360px]:sr-only"> filters</span>
                  </span>
                </Button>
              </Show>
            </p>
          </Show>
        </div>
        <Show when={all().length > 0}>
          <div class="sort">
            <SortPill />
          </div>
          <div class="filters" role="group" aria-label="Filter devices">
            <For each={filterMenus(deco.snapshot(), all(), filters())} keyed={(it) => it.key}>
              {(it) => <FilterPill filter={it()} />}
            </For>
          </div>
        </Show>
      </div>
      <Switch>
        <Match when={!deco.snapshot().clients_reported}>
          <p class="devices-none muted">Devices not reported</p>
        </Match>
        <Match when={all().length === 0}>
          <p class="devices-none muted">No devices were reported.</p>
        </Match>
        <Match when={rows().length === 0}>
          <p class="devices-none muted">No device matches these filters.</p>
        </Match>
        <Match when={rows().length > 0}>
          {/* On phones `display` takes the roles of a table away, so they are written out. */}
          <Table class="devices" role="table" data-sort={sort().key}>
            <TableCaption class="sr-only">Devices</TableCaption>
            <TableHeader role="rowgroup">
              <TableRow role="row">
                <For each={COLUMNS}>{(it) => <Head of={it.key} label={it.label} />}</For>
              </TableRow>
            </TableHeader>
            <TableBody role="rowgroup" ref={(it: HTMLTableSectionElement) => (body = it)}>
              {/* One list, so that a row with the focus can move from one part to the other. */}
              <For each={lines()} keyed={(it) => it.key}>
                {(it) => (
                  <Show when={it().device} fallback={<OfflineCount count={folded()} />}>
                    {(device) => <DeviceRow device={device()} />}
                  </Show>
                )}
              </For>
            </TableBody>
          </Table>
        </Match>
      </Switch>
    </div>
  )
}

function Head(props: { of: SortKey; label: string }) {
  const { sort, pressHeader } = useDeco().devices
  const sorted = () => sort().key === props.of
  const place = () => {
    if (props.of === "down" || props.of === "up") return `${props.of} text-right`
    // The class `name` is about the button of a device.
    return props.of === "name" ? undefined : props.of
  }
  return (
    <TableHead
      scope="col"
      role="columnheader"
      class={place()}
      aria-sort={sorted() ? (descending(sort()) ? "descending" : "ascending") : undefined}
    >
      <button type="button" onClick={() => pressHeader(props.of)}>
        {props.label}
        <Show when={sorted()}>{descending(sort()) ? <IconSortDown size={14} /> : <IconSortUp size={14} />}</Show>
      </button>
    </TableHead>
  )
}

/** Most devices that a Deco knows can be offline. They wait here, as in the flow, and the row stays where it is. */
function OfflineCount(props: { count: number }) {
  const { offlineOpen, setOfflineOpen } = useDeco().devices
  return (
    <TableRow role="row" class="offline">
      <TableCell role="cell" colspan={COLUMNS.length}>
        <button type="button" aria-expanded={offlineOpen() ? "true" : "false"} onClick={() => setOfflineOpen(!offlineOpen())}>
          <IconChevronDown size={16} />
          {props.count} offline
        </button>
      </TableCell>
    </TableRow>
  )
}

function DeviceRow(props: { device: Device }) {
  const deco = useDeco()
  const client = () => props.device.client
  const choice = () => ({ kind: "device" as const, key: props.device.key })
  const chosen = () => {
    const now = deco.chosen()
    return now?.kind === "device" && now.key === props.device.key
  }
  const icon = createMemo(() => deviceIcon(client().kind))
  return (
    <TableRow
      role="row"
      data-quiet={props.device.quiet ? "" : undefined}
      data-state={chosen() ? "selected" : undefined}
      onClick={(event: MouseEvent & { currentTarget: HTMLElement }) => {
        // A press that selects an address is not a press on the row.
        if ((event.target as Element).closest("button") || String(getSelection())) return
        event.currentTarget.querySelector("button")?.focus({ preventScroll: true })
        deco.choose(choice())
      }}
    >
      <TableCell role="cell" class="name">
        <button
          type="button"
          data-opener={openerOf(choice())}
          aria-pressed={chosen() ? "true" : "false"}
          onClick={() => deco.choose(choice())}
        >
          {icon()({})}
          <b dir="auto" title={clientName(client())}>
            {clientName(client())}
          </b>
        </button>
      </TableCell>
      <TableCell role="cell" class="unit">
        <bdi title={props.device.unitName}>{props.device.unitName}</bdi>
        {/* On phones the link stands here. Nothing known about either is said once. */}
        <Show when={props.device.unitName !== NOT_REPORTED || props.device.traits.link !== NOT_REPORTED}>
          <span class="also">, {props.device.traits.link}</span>
        </Show>
      </TableCell>
      <TableCell role="cell" class="link">
        {props.device.traits.link}
      </TableCell>
      <TableCell role="cell" class="ip">
        {client().ip || NOT_REPORTED}
      </TableCell>
      <TableCell role="cell" class="mac">
        {client().mac || NOT_REPORTED}
      </TableCell>
      <TableCell role="cell" class="down">
        <Rate text={props.device.down} />
      </TableCell>
      <TableCell role="cell" class="up">
        <Rate text={props.device.up} />
      </TableCell>
    </TableRow>
  )
}

const Rate = (props: { text: string }) => (
  <Show when={props.text === "- -"} fallback={props.text}>
    <span aria-hidden="true">- -</span>
    <span class="sr-only">No rate</span>
  </Show>
)

/** In place of the header on phones. Each column in its first direction. */
function SortPill() {
  const { sort, sortBy } = useDeco().devices
  return (
    <PillMenu
      title="Sort"
      label={`Sort: ${labelOf(sort().key)}`}
      align="end"
      pill={
        <>
          <IconSort size={15} />
          {labelOf(sort().key)}
        </>
      }
    >
      <DropdownMenuRadioGroup value={sort().key} onValueChange={(next) => sortBy(next as SortKey)}>
        {/* A phone never shows the MAC address. */}
        <For each={COLUMNS.filter((it) => it.key !== "mac" || sort().key === "mac")}>
          {(it) => (
            <DropdownMenuRadioItem value={it.key} closeOnSelect>
              {it.label}
            </DropdownMenuRadioItem>
          )}
        </For>
      </DropdownMenuRadioGroup>
    </PillMenu>
  )
}

function FilterPill(props: { filter: Filter }) {
  const { filters, toggle } = useDeco().devices
  const chosen = () => filters()[props.filter.key]
  const isChosen = (value: string) => chosen().some((it) => it.value === value)
  /** A Deco can have got another name since. */
  const only = () => props.filter.options.find((it) => isChosen(it.value))?.label
  return (
    <PillMenu
      title={props.filter.title}
      class="max-w-60 phone:shrink-0 phone:grow phone:px-2 phone:data-chosen:min-w-12 phone:data-chosen:max-w-max phone:data-chosen:basis-12 phone:data-chosen:grow-[1000]"
      chosen={chosen().length > 0}
      pill={
        <>
          {/* On phones the name of the only choice is enough to see, so that all four stay on one line. */}
          <span class={chosen().length === 1 ? "phone:sr-only" : undefined}>{props.filter.title}</span>{" "}
          <Show when={chosen().length > 0} fallback={<IconChevronDown size={14} />}>
            <b dir="auto" class="truncate">
              {chosen().length > 1 ? chosen().length : only()}
            </b>
          </Show>
        </>
      }
    >
      <For each={props.filter.options} keyed={(it) => it.value}>
        {(option) => (
          <DropdownMenuCheckboxItem
            value={option().value}
            label={option().label}
            checked={isChosen(option().value)}
            onCheckedChange={() => toggle(props.filter.key, option())}
          >
            <bdi class="min-w-0 text-left wrap-anywhere">{option().label}</bdi>
            <span class="ml-auto pl-5 text-muted-foreground">{option().count}</span>
          </DropdownMenuCheckboxItem>
        )}
      </For>
    </PillMenu>
  )
}
