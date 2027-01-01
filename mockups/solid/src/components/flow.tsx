import type { JSX } from "@solidjs/web"
import { createMemo, For, Show } from "solid-js"
import { ClientIcon, DecoIcon, IconGlobe, IconOpen, IconRouter } from "~/components/icons"
import { ToggleGroup, ToggleGroupItem } from "~/components/ui/toggle-group"
import { type Band, BANDS, type Client, type Unit } from "~/data"
import { linkLevel, rate } from "~/lib/format"
import { fitsColumns, planColumns } from "~/lib/layout"
import { useFlow } from "~/state"

/** Internet, then the router if there is one, then every Deco with its devices. */
export function FlowView() {
  const flow = useFlow()
  const columns = createMemo(() => fitsColumns(flow.view().width, flow.view().page, flow.home.units.length, flow.ap()))
  return (
    <Show when={columns()} fallback={<Tree />}>
      <Columns />
    </Show>
  )
}

const pressed = (is: boolean) => (is ? "true" : "false")

function useParts() {
  const flow = useFlow()
  return {
    flow,
    internet: () => (flow.ui.state === "down" ? "No connection" : flow.past() ? "Was online" : "Online"),
    dim: (client: Client) => (flow.ui.highlight && flow.ui.highlight !== client.band ? "" : undefined),
    share: (client: Client) => (flow.down(client) / flow.busiest()).toFixed(3),
    /** What a screen reader says for a device. */
    clientName: (it: Client) => {
      const speed = flow.down(it) ? `${rate(flow.down(it))} down` : flow.rateOf(it).toLowerCase()
      return [it.name, BANDS[it.band], speed, flow.up(it) && `${rate(flow.up(it))} up`].filter(Boolean).join(", ")
    },
    unitName: (it: Unit) => {
      if (!flow.unitOn(it)) return `${it.name}, offline`
      const place = it.parent ? `${linkLevel(it).toLowerCase()}, connected through ${flow.unit(it.parent)?.name}` : "main Deco"
      return `${it.name}, online, ${place}, ${rate(flow.total(it.id, flow.down))} down, ${flow.clientsOf(it.id).length} devices`
    },
  }
}

/** Below the name of a Deco. */
function Caption(props: { unit: Unit; short: boolean }) {
  const flow = useFlow()
  return (
    <Show when={flow.unitOn(props.unit)} fallback={<small class="warn-text">Offline</small>}>
      <small class="muted">
        {props.short && props.unit.next
          ? "Update ready"
          : `${props.unit.parent ? linkLevel(props.unit) : "Main Deco"}${props.unit.next ? ", update ready" : ""}`}
      </small>
    </Show>
  )
}

/** One column per Deco. The line under each device is also its share of the busiest one. */
function Columns() {
  const { flow, internet, clientName, unitName, dim, share } = useParts()
  const plan = createMemo(() =>
    planColumns({
      width: flow.view().width,
      page: flow.view().page,
      units: flow.home.units,
      ap: flow.ap(),
      down: flow.ui.state === "down",
      panel: flow.ui.selected !== null,
      isOn: flow.unitOn,
    }),
  )
  /** A short list shows everything at once, if the window is high enough. */
  const roomy = createMemo(() => flow.view().height >= 800 && flow.home.units.every((it) => flow.clientsOf(it.id).length <= 8))
  const isOpen = (id: string) => flow.ui.open[id] ?? roomy()

  const Device = (props: { client: Client }) => (
    <li>
      <button
        type="button"
        class="device"
        data-id={props.client.id}
        data-quiet={flow.down(props.client) ? undefined : ""}
        data-dim={dim(props.client)}
        aria-label={clientName(props.client)}
        aria-pressed={pressed(flow.ui.selected === props.client.id)}
        onClick={() => flow.select(props.client.id)}
      >
        <b title={props.client.name}>{props.client.name}</b>
        <span class="rate">{flow.rateOf(props.client)}</span>
        <small class="link">{BANDS[props.client.band]}</small>
        <small class="up text-right">{flow.up(props.client) ? `${rate(flow.up(props.client))} up` : ""}</small>
        <Show when={flow.down(props.client)}>
          <i style={{ "--share": share(props.client) }} />
        </Show>
      </button>
    </li>
  )

  return (
    <div class="columns" data-tight={plan().tight ? "" : undefined} style={{ "--rise": `${plan().rise}px` }}>
      <svg class="wires" height="100" aria-hidden="true">
        <For each={plan().wires} keyed={false}>
          {(it) => <path d={it().path} data-kind={it().kind} />}
        </For>
        <For each={plan().labels} keyed={false}>
          {(it) => (
            <text x={it().x} y={it().y + 4}>
              {flow.total(it().unit, flow.down) ? rate(flow.total(it().unit, flow.down)) : ""}
            </text>
          )}
        </For>
      </svg>
      <div class="column" style={{ width: `${plan().one}px` }}>
        <button type="button" class="column-head" data-lead onClick={() => flow.goToSection("internet")}>
          <div class="node" data-kind={flow.ui.state === "down" ? "bad" : undefined}>
            <IconGlobe size={19} />
          </div>
          <span>
            <b>Internet</b>
            <small class={flow.ui.state === "down" ? "bad-text" : "muted"}>{internet()}</small>
          </span>
        </button>
      </div>
      <Show when={flow.ap()}>
        <div class="column" style={{ width: `${plan().one}px` }}>
          <button type="button" class="column-head" data-lead onClick={() => flow.goToSection("router")}>
            <div class="node" data-kind="router">
              <IconRouter size={19} />
            </div>
            <span>
              <b>Router</b>
            </span>
          </button>
        </div>
      </Show>
      <For each={flow.home.units}>
        {(unit) => {
          const rows = createMemo(() => flow.rowsOf(unit.id))
          const open = () => isOpen(unit.id)
          return (
            <section class="column" aria-label={unit.name} style={{ width: `${plan().column}px`, "margin-right": `${plan().gap}px` }}>
              <button
                type="button"
                class="column-head"
                data-id={unit.id}
                aria-label={unitName(unit)}
                aria-pressed={pressed(flow.ui.selected === unit.id)}
                onClick={() => flow.select(unit.id)}
              >
                <div class="node" data-kind={flow.unitOn(unit) ? "deco" : "off"}>
                  <DecoIcon model={unit.model} off={!flow.unitOn(unit)} size={26} />
                </div>
                <span>
                  <b title={unit.name}>{unit.name}</b>
                  <Caption unit={unit} short={plan().column + plan().gap < 200} />
                </span>
              </button>
              <ul>
                <For each={open() ? [...rows().busy, ...rows().rest] : rows().busy}>{(it) => <Device client={it} />}</For>
                <Show when={rows().rest.length}>
                  <li>
                    <FoldButton class="device more" id={unit.id} open={open()} text={flow.folded(rows().rest)} />
                  </li>
                </Show>
              </ul>
            </section>
          )
        }}
      </For>
    </div>
  )
}

function FoldButton(props: { id: string; open: boolean; text: string; class: string; children?: JSX.Element }) {
  const flow = useFlow()
  return (
    <button
      type="button"
      class={props.class}
      aria-expanded={pressed(props.open)}
      onClick={() =>
        flow.setUi((d) => {
          d.open[props.id] = !props.open
        })
      }
    >
      <Show when={props.children} fallback={<span class="col-span-2">{props.open ? "Show less" : props.text}</span>}>
        <span class="name">
          {props.children}
          <IconOpen size={17} class={props.open ? "rotate-180" : undefined} />
          <small>{props.open ? "Show less" : props.text}</small>
        </span>
      </Show>
    </button>
  )
}

/** The same order, top to bottom, with one line per device. Every phone shows this. */
function Tree() {
  const { flow, internet, clientName, unitName, dim, share } = useParts()

  /** One step per level: does the line of that level go on below this row? */
  const Guides = (props: { lines: boolean[] }) => (
    <For each={props.lines} keyed={false}>
      {(goesOn, i) => (
        <span
          class="guide"
          aria-hidden="true"
          data-line={i === props.lines.length - 1 ? (goesOn() ? "branch" : "end") : goesOn() ? "through" : undefined}
        />
      )}
    </For>
  )

  const Device = (props: { client: Client; lines: boolean[] }) => (
    <li>
      <button
        type="button"
        class="tree-row"
        data-id={props.client.id}
        data-dim={dim(props.client)}
        aria-label={clientName(props.client)}
        aria-pressed={pressed(flow.ui.selected === props.client.id)}
        onClick={() => flow.select(props.client.id)}
      >
        <span class="name">
          <Guides lines={props.lines} />
          <ClientIcon name={props.client.icon} />
          <b title={props.client.name}>{props.client.name}</b>
        </span>
        <span class="muted wide">{BANDS[props.client.band]}</span>
        <span class="muted wide">{props.client.ip}</span>
        <span class={["down", { muted: !flow.down(props.client) }]}>
          <Show when={flow.down(props.client)}>
            <i style={{ "--share": share(props.client) }} />
          </Show>
          {flow.rateOf(props.client)}
        </span>
        <span class="up wide">{flow.up(props.client) ? rate(flow.up(props.client)) : ""}</span>
      </button>
    </li>
  )

  const Branch = (props: { unit: Unit; lines: boolean[] }) => {
    const rows = createMemo(() => flow.rowsOf(props.unit.id))
    const open = () => flow.ui.open[`t${props.unit.id}`] ?? false
    const shown = () => (open() ? [...rows().busy, ...rows().rest] : rows().busy)
    const next = () => flow.behind(props.unit.id)
    const folds = () => rows().rest.length > 0
    return (
      <li>
        <button
          type="button"
          class="tree-row"
          data-deco
          data-id={props.unit.id}
          aria-label={unitName(props.unit)}
          aria-pressed={pressed(flow.ui.selected === props.unit.id)}
          onClick={() => flow.select(props.unit.id)}
        >
          <span class="name">
            <Guides lines={props.lines} />
            <DecoIcon model={props.unit.model} off={!flow.unitOn(props.unit)} size={21} />
            <span class="both">
              <b title={props.unit.name}>{props.unit.name}</b>
              <Caption unit={props.unit} short={flow.view().width <= 400} />
            </span>
          </span>
          <span class="muted wide">{props.unit.model}</span>
          <span class="muted wide">{props.unit.ip}</span>
          <span class={["down", { "warn-text": !flow.unitOn(props.unit) }]}>
            <Show when={flow.unitOn(props.unit)} fallback="Offline">
              <b>{rate(flow.total(props.unit.id, flow.down))}</b>
            </Show>
          </span>
          <span class="up wide">{flow.total(props.unit.id, flow.up) ? rate(flow.total(props.unit.id, flow.up)) : ""}</span>
        </button>
        <ul>
          <For each={shown()}>
            {(it, i) => <Device client={it} lines={[...props.lines, i() < shown().length - 1 || folds() || next().length > 0]} />}
          </For>
          <Show when={folds()}>
            <li>
              <FoldButton class="tree-row" id={`t${props.unit.id}`} open={open()} text={flow.folded(rows().rest)}>
                <Guides lines={[...props.lines, next().length > 0]} />
              </FoldButton>
            </li>
          </Show>
          <For each={next()}>{(it, i) => <Branch unit={it} lines={[...props.lines, i() < next().length - 1]} />}</For>
        </ul>
      </li>
    )
  }

  return (
    <div>
      <div class="tree-row tree-head" aria-hidden="true">
        <span>Name</span>
        <span>Link</span>
        <span>Address</span>
        <span>Download</span>
        <span>Upload</span>
      </div>
      <ul aria-label="Network">
        <li>
          <button type="button" class="tree-row" data-deco onClick={() => flow.goToSection("internet")}>
            <span class="name">
              <IconGlobe size={18} />
              <span class="both">
                <b>Internet</b>
                <small class={flow.ui.state === "down" ? "bad-text" : undefined}>{internet()}</small>
              </span>
            </span>
            <span class="wide" />
            <span class="muted wide">{flow.ap() ? "" : "203.0.113.42"}</span>
          </button>
        </li>
        <Show when={flow.ap()}>
          <li>
            <button type="button" class="tree-row" data-deco onClick={() => flow.goToSection("router")}>
              <span class="name">
                <Guides lines={[false]} />
                <IconRouter size={18} class="router-icon" />
                <b>Router</b>
              </span>
            </button>
          </li>
        </Show>
        <Branch unit={flow.home.units[0]} lines={flow.ap() ? [false, false] : [false]} />
      </ul>
    </div>
  )
}

const LINKS: Band[] = ["w", "6", "5", "2"]

/** Dims every device on another link. At most one is chosen, and choosing it again ends that. */
export function Highlight() {
  const flow = useFlow()
  return (
    <div class="under">
      <span class="muted" id="highlight">
        Highlight
      </span>
      <ToggleGroup
        aria-labelledby="highlight"
        variant="outline"
        spacing={1.5}
        class="phone:w-full phone:gap-y-3 max-[360px]:grid max-[360px]:grid-cols-2"
        value={flow.ui.highlight ? [flow.ui.highlight] : []}
        onValueChange={(value) =>
          flow.setUi((d) => {
            d.highlight = (value[0] as Band | undefined) ?? null
          })
        }
      >
        <For each={LINKS}>
          {(band) => (
            <ToggleGroupItem value={band} class="phone:grow phone:px-1.5">
              {BANDS[band]}
              <small class="text-caption text-muted-foreground">{flow.online().filter((it) => it.band === band).length}</small>
            </ToggleGroupItem>
          )}
        </For>
      </ToggleGroup>
    </div>
  )
}
