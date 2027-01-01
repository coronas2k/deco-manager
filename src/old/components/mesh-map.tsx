import { createMemo, createSignal, For, onSettled, Show } from "solid-js"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import type { UiUnit } from "~/bindings/UiUnit"
import { IconDeco, IconInternet } from "~/old/components/icons"
import { RouterText, StatusDot } from "~/old/components/parts"
import type { Tone } from "~/lib/connection"
import { unitTitle } from "~/lib/format"
import { linkLevel, type MeshNode, meshNodes, meshTree } from "~/lib/mesh"

const MIN_PITCH = 120
const MAX_PITCH = 160
const ROW = 112
const NODE = 48
const GAP = 6
const MAX_ROWS = 4

type MapProps = { snapshot: UiSnapshot; onUnit: (unit: UiUnit) => void }

/** The internet and every Deco, joined the way they are connected. */
export function MeshMap(props: MapProps) {
  const [width, setWidth] = createSignal(0)
  const mesh = createMemo(() => meshTree(props.snapshot.units))
  const pitch = () => Math.min(MAX_PITCH, width() / mesh().columns)
  const fits = () => mesh().rows <= MAX_ROWS && mesh().columns * MIN_PITCH <= width()

  let region!: HTMLDivElement
  onSettled(() => {
    const observer = new ResizeObserver(() => setWidth(region.clientWidth))
    observer.observe(region)
    setWidth(region.clientWidth)
    return () => observer.disconnect()
  })

  return (
    <div ref={region} class="py-4" data-testid="mesh-map">
      <Show when={width() > 0}>
        <Show when={fits()} fallback={<TreeList {...props} root={mesh().root} />}>
          <ul aria-label="Mesh map" class="relative" style={{ height: `${mesh().rows * ROW - 16}px` }}>
            <svg aria-hidden="true" class="pointer-events-none absolute inset-0 size-full overflow-visible text-map-line">
              <For each={meshNodes(mesh().root)}>{(node) => <Connector node={node} pitch={pitch()} />}</For>
            </svg>
            <li>
              <InternetNode internet={props.snapshot.internet} pitch={pitch()} />
              <Show when={mesh().root}>
                {(root) => (
                  <ul>
                    <UnitNode {...props} node={root()} pitch={pitch()} />
                  </ul>
                )}
              </Show>
            </li>
          </ul>
        </Show>
      </Show>
      <Show when={props.snapshot.units.length === 0}>
        <p class="text-muted-foreground">No Deco units were reported.</p>
      </Show>
    </div>
  )
}

function Connector(props: { node: MeshNode; pitch: number }) {
  const path = () => {
    const { column, row, parent } = props.node
    const parentRow = parent?.row ?? 0
    const y = row * ROW + NODE / 2
    const end = (column + 0.5) * props.pitch - NODE / 2 - GAP
    const start = (column - 0.5) * props.pitch + NODE / 2 + GAP
    if (row === parentRow) return `M${start} ${y}H${end}`
    return `M${column * props.pitch} ${parentRow * ROW + NODE / 2}V${y}H${end}`
  }
  return (
    <path
      d={path()}
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-dasharray={props.node.unit.online ? undefined : "4 4"}
    />
  )
}

const CELL = "absolute flex flex-col items-center gap-1.5 px-1 text-center"
const CIRCLE =
  "relative flex size-12 shrink-0 items-center justify-center rounded-full border-[1.5px] border-map-line bg-background"
const HALO = "absolute -right-0.5 -bottom-0.5 size-2.5 ring-2 ring-background"

function internetStatus(internet: string): [Tone, string] {
  if (internet === "online") return ["ok", "Online"]
  if (internet === "offline") return ["destructive", "Offline"]
  return ["idle", "Not reported"]
}

function InternetNode(props: { internet: string; pitch: number }) {
  return (
    <div class={[CELL, "top-0 left-0"]} style={{ width: `${props.pitch}px` }}>
      <span class={CIRCLE}>
        <IconInternet size={22} />
        <StatusDot tone={internetStatus(props.internet)[0]} class={HALO} />
      </span>
      <Labels name="Internet" caption={internetStatus(props.internet)[1]} />
    </div>
  )
}

function UnitNode(props: MapProps & { node: MeshNode; pitch: number }) {
  const unit = () => props.node.unit
  const clients = () => clientsOn(props.snapshot, unit())
  return (
    <li>
      <button
        type="button"
        data-opener={unit().mac}
        aria-label={unitName(props.snapshot, props.node)}
        onClick={() => props.onUnit(unit())}
        class={[CELL, "group rounded-md"]}
        style={{
          width: `${props.pitch}px`,
          left: `${props.node.column * props.pitch}px`,
          top: `${props.node.row * ROW}px`,
        }}
      >
        <span class={[CIRCLE, "group-hover:bg-accent group-active:bg-accent"]}>
          <IconDeco size={22} />
          <Show when={clients() !== null}>
            <span class="absolute -top-1.5 -right-2 min-w-5 rounded-full bg-accent px-1 text-caption/5 font-medium ring-2 ring-background">
              {clients()}
            </span>
          </Show>
          <StatusDot tone={unit().online ? "ok" : "warn"} class={HALO} />
        </span>
        <Labels name={unitTitle(unit().nickname, unit().main)} caption={unitCaption(unit())} />
      </button>
      <Show when={props.node.children.length > 0}>
        <ul>
          <For each={props.node.children} keyed={nodeKey}>
            {(child) => <UnitNode {...props} node={child()} />}
          </For>
        </ul>
      </Show>
    </li>
  )
}

function Labels(props: { name: string; caption: string }) {
  return (
    <span class="block w-full">
      <RouterText text={props.name} class="text-center text-caption font-semibold" />
      <span class="block truncate text-caption text-muted-foreground">{props.caption}</span>
    </span>
  )
}

/** The same tree as rows, for narrow regions and large networks. */
function TreeList(props: MapProps & { root: MeshNode | null }) {
  return (
    <ul aria-label="Mesh map">
      <li class="flex min-h-11 items-center justify-between gap-6 border-b border-border last:border-b-0 pointer-coarse:min-h-13">
        <span class="font-medium">Internet</span>
        <span class="text-muted-foreground">{internetStatus(props.snapshot.internet)[1]}</span>
      </li>
      <For each={meshNodes(props.root)} keyed={nodeKey}>
        {(node) => (
          <li class="border-b border-border last:border-b-0">
            <button
              type="button"
              data-opener={node().unit.mac}
              aria-label={unitName(props.snapshot, node())}
              onClick={() => props.onUnit(node().unit)}
              class="flex min-h-11 w-full items-center justify-between gap-6 text-left hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent pointer-coarse:min-h-13"
            >
              <span class={["min-w-0 font-medium", INDENT[Math.min(node().column, INDENT.length) - 1]]}>
                <RouterText text={unitTitle(node().unit.nickname, node().unit.main)} />
              </span>
              <span class="max-w-3/5 shrink-0 text-right text-muted-foreground">{rowCaption(props.snapshot, node().unit)}</span>
            </button>
          </li>
        )}
      </For>
    </ul>
  )
}

const INDENT = ["pl-4", "pl-8", "pl-12", "pl-16"]

const nodeKey = (node: MeshNode) => node.unit.mac || node.unit

/** Online clients on one Deco, or null when the router did not report clients. */
function clientsOn(snap: UiSnapshot, unit: UiUnit): number | null {
  if (!snap.clients_reported) return null
  return snap.clients.filter((client) => client.online && client.unit_mac === unit.mac).length
}

function clientsText(count: number): string {
  return `${count} ${count === 1 ? "client" : "clients"}`
}

function unitCaption(unit: UiUnit): string {
  if (!unit.online) return "Offline"
  return unit.main ? "Main" : linkLevel(unit.signal)
}

function rowCaption(snap: UiSnapshot, unit: UiUnit): string {
  const clients = clientsOn(snap, unit)
  return [unitCaption(unit), clients === null ? "" : clientsText(clients)].filter(Boolean).join(" · ")
}

function unitName(snap: UiSnapshot, node: MeshNode): string {
  const { unit, parent } = node
  const clients = clientsOn(snap, unit)
  return [
    unitTitle(unit.nickname, unit.main),
    unit.online ? "online" : "offline",
    unit.main ? "main Deco" : unit.online && linkLevel(unit.signal).toLowerCase(),
    parent && `connected through ${unitTitle(parent.unit.nickname, parent.unit.main)}`,
    clients !== null && `${clientsText(clients)} online`,
  ]
    .filter(Boolean)
    .join(", ")
}
