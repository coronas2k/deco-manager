import type { JSX } from "@solidjs/web"
import { createMemo, flush, For, Show } from "solid-js"
import { ClientIcon, IconDown, IconOpen, IconSort, IconUp } from "~/components/icons"
import { Button } from "~/components/ui/button"
import {
  DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup, DropdownMenuLabel, DropdownMenuRadioGroup,
  DropdownMenuRadioItem, DropdownMenuTrigger,
} from "~/components/ui/dropdown-menu"
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from "~/components/ui/table"
import { type Band, BANDS, type Client } from "~/data"
import { byName, rate } from "~/lib/format"
import { type FilterKey, type SortKey, useFlow } from "~/state"

const TITLES: Record<SortKey, string> = { name: "Name", unit: "Deco", band: "Link", ip: "IP address", mac: "MAC address", down: "Download", up: "Upload" }
const KEYS = Object.keys(TITLES) as SortKey[]
const LINKS: Band[] = ["w", "6", "5", "2"]
const STATUSES: [string, string][] = [["active", "Active"], ["idle", "Idle"], ["offline", "Offline"]]
/** Words start from A, rates from the highest. */
const highFirst = (key: SortKey) => key === "down" || key === "up"

/** A pill that opens a menu. On a phone the menu is a sheet, which then says what it is about. */
function PillMenu(props: { title: string; label?: string; chosen?: boolean; align?: "start" | "end"; class?: string; pill: JSX.Element; children: JSX.Element }) {
  return (
    <DropdownMenu presentation="auto">
      <DropdownMenuTrigger
        render={(part) => (
          <Button {...part} variant="pill" class={props.class} aria-label={props.label} data-chosen={props.chosen ? "" : undefined}>
            {props.pill}
          </Button>
        )}
      />
      <DropdownMenuContent align={props.align ?? "start"} sideOffset={6} class="min-w-44">
        <DropdownMenuGroup>
          <DropdownMenuLabel class="hidden in-data-[presentation=sheet]:block">{props.title}</DropdownMenuLabel>
          {props.children}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

export function Devices() {
  const flow = useFlow()
  const key = () => flow.ui.sort
  const falling = () => highFirst(key()) !== flow.ui.turned
  const sortBy = (next: SortKey, turns: boolean) =>
    flow.setUi((d) => {
      d.turned = turns && d.sort === next ? !d.turned : false
      d.sort = next
    })

  const value = (it: Client): string | number => {
    switch (key()) {
      case "unit":
        return flow.unit(it.unit)?.name ?? ""
      case "band":
        return LINKS.indexOf(it.band)
      case "ip":
        return it.ip.split(".").reduce((sum, part) => sum * 256 + Number(part), 0)
      case "down":
        return flow.down(it)
      case "up":
        return flow.up(it)
      default:
        return key() === "mac" ? it.mac : it.name
    }
  }
  const list = createMemo(() => {
    const turn = falling() ? -1 : 1
    return flow.home.clients
      .filter((it) => flow.fits(it))
      .map((client) => ({ client, value: value(client), off: highFirst(key()) && !flow.isOn(client) }))
      .sort((a, b) => {
        const order =
          typeof a.value === "string" ? a.value.localeCompare(String(b.value), undefined, { numeric: true }) : a.value - Number(b.value)
        return Number(a.off) - Number(b.off) || turn * order || byName(a.client, b.client)
      })
      .map((it) => it.client)
  })

  let heading!: HTMLHeadingElement
  const filtered = () => Object.values(flow.ui.filter).some((it) => it.length)
  const clear = () => {
    flow.clearFilter()
    flush()
    // The button that was pressed is gone now.
    heading.focus({ preventScroll: true })
  }
  const filters = createMemo((): { key: FilterKey; title: string; options: [value: string, text: string][] }[] => {
    const all = flow.home.clients
    return [
      { key: "unit", title: "Deco", options: flow.home.units.map((it) => [it.id, it.name]) },
      { key: "kind", title: "Type", options: [...new Set(all.map((it) => it.kind))].sort((a, b) => a.localeCompare(b)).map((it) => [it, it]) },
      { key: "band", title: "Link", options: LINKS.filter((band) => all.some((it) => it.band === band)).map((it) => [it, BANDS[it]]) },
      { key: "status", title: "Status", options: STATUSES },
    ]
  })
  /** How many devices each value would show, beside the other filters. */
  const count = (key: FilterKey, value: string) => flow.home.clients.filter((it) => flow.traits(it)[key] === value && flow.fits(it, key)).length

  const busy = (it: Client) => flow.down(it) > 0 || flow.up(it) > 0
  const download = (it: Client) => (!flow.isOn(it) ? "Offline" : busy(it) ? (flow.down(it) ? rate(flow.down(it)) : "0 kbps") : "Idle")
  const upload = (it: Client) => (busy(it) ? (flow.up(it) ? rate(flow.up(it)) : "0 kbps") : "—")

  const Head = (props: { of: SortKey; class?: string }) => (
    <TableHead scope="col" class={props.class} aria-sort={key() === props.of ? (falling() ? "descending" : "ascending") : undefined}>
      <button type="button" onClick={() => sortBy(props.of, true)}>
        {TITLES[props.of]}
        <Show when={key() === props.of}>{falling() ? <IconDown size={14} /> : <IconUp size={14} />}</Show>
      </button>
    </TableHead>
  )

  return (
    <div class="page">
      <div class="devices-head">
        <div>
          <h1 ref={heading} tabindex="-1">Devices</h1>
          <p class="devices-count muted">
            <Show when={!filtered()}>
              {flow.online().length} of {flow.home.clients.length} {flow.past() ? "were " : ""}online
            </Show>
            <span role="status">{filtered() ? `${list().length} of ${flow.home.clients.length} devices` : ""}</span>
            <Show when={filtered()}>
              <Button variant="text" class="phone:min-h-0 pointer-coarse:relative pointer-coarse:min-h-0 pointer-coarse:after:absolute pointer-coarse:after:-inset-x-1.5 pointer-coarse:after:-top-5 pointer-coarse:after:-bottom-1.75 tablet:after:-bottom-2.25" onClick={clear}>
                <span>
                  Clear<span class="max-[360px]:sr-only"> filters</span>
                </span>
              </Button>
            </Show>
          </p>
        </div>
        <div class="sort">
          <PillMenu
            title="Sort"
            label={`Sort: ${TITLES[key()]}`}
            align="end"
            pill={
              <>
                <IconSort size={15} />
                {TITLES[key()]}
              </>
            }
          >
            <DropdownMenuRadioGroup value={key()} onValueChange={(next) => sortBy(next as SortKey, false)}>
              <For each={KEYS.filter((it) => it !== "mac" || key() === "mac")}>
                {(it) => (
                  <DropdownMenuRadioItem value={it} closeOnSelect>
                    {TITLES[it]}
                  </DropdownMenuRadioItem>
                )}
              </For>
            </DropdownMenuRadioGroup>
          </PillMenu>
        </div>
        <div class="filters" role="group" aria-label="Filter devices">
          <For each={filters()} keyed={(it) => it.key}>
            {(it) => {
              const chosen = () => it().options.filter(([value]) => flow.ui.filter[it().key].includes(value))
              return (
                <PillMenu
                  title={it().title}
                  class="phone:shrink-0 phone:grow phone:px-2 phone:data-chosen:min-w-12 phone:data-chosen:shrink"
                  chosen={chosen().length > 0}
                  pill={
                    <>
                      {/* On phones the name of the only choice is enough to see, so that all four stay on one line. */}
                      <span class={chosen().length === 1 ? "phone:sr-only" : undefined}>{it().title}</span>
                      <Show when={chosen().length} fallback={<IconOpen size={14} />}>
                        <b class="truncate">{chosen().length > 1 ? chosen().length : chosen()[0]?.[1]}</b>
                      </Show>
                    </>
                  }
                >
                  <For each={it().options} keyed={([value]) => value}>
                    {(option) => (
                      <DropdownMenuCheckboxItem
                        value={option()[0]}
                        label={option()[1]}
                        checked={flow.ui.filter[it().key].includes(option()[0])}
                        onCheckedChange={() => flow.toggleFilter(it().key, option()[0])}
                      >
                        {option()[1]}
                        <span class="ml-auto pl-5 text-muted-foreground">{count(it().key, option()[0])}</span>
                      </DropdownMenuCheckboxItem>
                    )}
                  </For>
                </PillMenu>
              )
            }}
          </For>
        </div>
      </div>
      <Show when={!list().length}>
        <p class="devices-none muted">No device matches these filters.</p>
      </Show>
      {/* On phones `display` takes the roles of a table away, so they are written out. */}
      <Table class="devices" role="table" hidden={!list().length}>
        <TableCaption class="sr-only">Devices</TableCaption>
        <TableHeader role="rowgroup">
          <TableRow role="row">
            <Head of="name" />
            <Head of="unit" />
            <Head of="band" class="link" />
            <Head of="ip" />
            <Head of="mac" class="mac" />
            <Head of="down" class="number text-right" />
            <Head of="up" class="number text-right" />
          </TableRow>
        </TableHeader>
        <TableBody role="rowgroup">
          <For each={list()}>
            {(it) => (
              <TableRow
                role="row"
                data-quiet={busy(it) ? undefined : ""}
                data-state={flow.ui.selected === it.id ? "selected" : undefined}
                onClick={(event) => {
                  if ((event.target as Element).closest("button") || String(getSelection())) return
                  event.currentTarget.querySelector("button")?.focus({ preventScroll: true })
                  flow.select(it.id)
                }}
              >
                <TableCell role="cell" class="name">
                  <button type="button" aria-pressed={flow.ui.selected === it.id ? "true" : "false"} onClick={() => flow.select(it.id)}>
                    <ClientIcon name={it.icon} />
                    <b title={it.name}>{it.name}</b>
                  </button>
                </TableCell>
                <TableCell role="cell" class="deco">
                  {flow.unit(it.unit)?.name}
                  <span class="also">, {BANDS[it.band]}</span>
                </TableCell>
                <TableCell role="cell" class="link">
                  {BANDS[it.band]}
                </TableCell>
                <TableCell role="cell" class="ip">
                  {it.ip}
                </TableCell>
                <TableCell role="cell" class="mac">
                  {it.mac}
                </TableCell>
                <TableCell role="cell" class="number" data-hidden-on-phones={key() === "up" ? "" : undefined}>
                  {download(it)}
                </TableCell>
                <TableCell role="cell" class="number" data-hidden-on-phones={key() === "up" ? undefined : ""}>
                  {upload(it)}
                </TableCell>
              </TableRow>
            )}
          </For>
        </TableBody>
      </Table>
    </div>
  )
}
