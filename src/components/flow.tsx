import { Dynamic, type JSX } from "@solidjs/web"
import { createMediaQuery } from "@solid-primitives/media"
import { createEffect, createMemo, createSignal, For, onSettled, Show, untrack } from "solid-js"
import type { UiClient } from "~/bindings/UiClient"
import { DecoIcon, deviceIcon, IconChevronDown, IconInternet, IconRouter } from "~/components/icons"
import { NOT_REPORTED } from "~/components/parts"
import { clientName } from "~/lib/clients"
import { PAGE_PADDING } from "~/lib/columns"
import {
  countLabel,
  type DecoGroup,
  decoName,
  decoSpeech,
  deviceRate,
  deviceSpeech,
  deviceUp,
  type Flow,
  type Group,
  isShort,
  linkWord,
  NO_RATE,
} from "~/lib/flow"
import { planColumns } from "~/lib/flow-plan"
import { addressIn, connLabel, rateLabel } from "~/lib/format"
import { isAccessPoint } from "~/lib/mode"
import { clientKey } from "~/lib/overview"
import { type Choice, openerOf, useDeco } from "~/state"

/** Internet, then the router if there is one, then every Deco with its devices. C-08. */
export function FlowView(props: { flow: Flow }) {
  const deco = useDeco()
  let root!: HTMLDivElement
  // A row that moves to another place in the page loses the focus.
  createEffect(
    () => {
      const focused = props.flow && document.activeElement
      return focused instanceof HTMLElement && root?.contains(focused) ? { focused, opener: focused.dataset.opener } : null
    },
    (before) => {
      if (!before?.opener || document.activeElement === before.focused) return
      root.querySelector<HTMLElement>(`[data-opener="${CSS.escape(before.opener)}"]`)?.focus({ preventScroll: true })
    },
  )
  return (
    <div ref={root}>
      <Show when={deco.flowForm() === "columns"} fallback={<Tree flow={props.flow} />}>
        <Columns flow={props.flow} />
      </Show>
      <Show when={!deco.snapshot().clients_reported}>
        <p class="muted mt-6">Devices not reported</p>
      </Show>
    </div>
  )
}

const pressed = (is: boolean) => (is ? "true" : "false")

/** What both forms say and do. */
function useParts() {
  const deco = useDeco()
  const snap = deco.snapshot
  const isChosen = (choice: Choice) => {
    const now = deco.chosen()
    return now !== null && openerOf(now) === openerOf(choice)
  }
  const opens = (choice: () => Choice) => ({
    get "data-opener"() {
      return openerOf(choice())
    },
    get "aria-pressed"() {
      return pressed(isChosen(choice()))
    },
    onClick: () => deco.choose(choice()),
  })
  return {
    deco,
    snap,
    accessPoint: () => isAccessPoint(snap()),
    down: () => snap().internet === "offline",
    internet: () => {
      switch (snap().internet) {
        case "online":
          return deco.past() ? "Was online" : "Online"
        case "offline":
          return deco.past() ? "Was offline" : "No connection"
        default:
          return NOT_REPORTED
      }
    },
    noDecos: () => (snap().units_reported ? "No Decos were reported." : "Decos not reported"),
    deviceButton: (client: () => UiClient) => opens(() => ({ kind: "device", key: clientKey(client()) })),
    decoButton: (group: () => DecoGroup) => opens(() => ({ kind: "deco", key: group().key })),
    decoSpeech: ({ deco: it, top, rest }: DecoGroup) =>
      decoSpeech(it, snap().clients_reported ? top.length + rest.length : null, deco.past()),
    /** Set on a device that the highlight does not mean. */
    dim: (client: UiClient) => {
      const link = deco.network.highlight()
      return link !== null && link !== connLabel(client.interface) ? "" : undefined
    },
  }
}

/** The devices of one group, and the count behind which most of them stand. */
function createFold(group: () => Group, startsOpen: () => boolean) {
  const { network } = useDeco()
  const folds = () => group().rest.length > 0
  const open = () => network.opened()[group().key] ?? startsOpen()
  return {
    folds,
    shown: () => (open() ? [...group().top, ...group().rest] : group().top),
    text: () => (open() ? "Show less" : countLabel(group().rest)),
    isOpen: open,
    button: {
      get "aria-expanded"() {
        return pressed(open())
      },
      get "data-opener"() {
        return `count:${group().key}`
      },
      onClick: () => network.setOpen(group().key, !open()),
    },
  }
}

/** A rate, or the word in its place. A screen reader would spell out the dashes. */
export const RateText = (props: { text: string }) => (
  <Show when={props.text === NO_RATE} fallback={props.text}>
    <span aria-hidden="true">{NO_RATE}</span>
    <span class="sr-only">No rate</span>
  </Show>
)

/** A name from the router, on one line. */
const Name = (props: { text: string }) => (
  <b dir="auto" title={props.text}>
    {props.text}
  </b>
)

/** Its download as a part of the largest one on the page. */
const Bar = (props: { client: UiClient; busiest: number }) => (
  <Show when={!deviceRate(props.client).quiet && props.client.down_kbps > 0}>
    <i style={{ "--share": (props.client.down_kbps / props.busiest).toFixed(3) } as JSX.CSSProperties} />
  </Show>
)

/** Below the name of a Deco. `short` when there is room for one thing only. */
function Caption(props: { group: DecoGroup; short: boolean }) {
  const unit = () => props.group.deco.unit
  const text = () => {
    const place = props.group.deco.main ? "Main Deco" : linkWord(unit().signal)
    if (!unit().need_upgrade) return place
    return props.short || !place ? "Update ready" : `${place}, update ready`
  }
  return (
    <Show when={unit().online} fallback={<small class="warn-text">Offline</small>}>
      <small class="muted">{text()}</small>
    </Show>
  )
}

/** One column per Deco. The line under each device is also its share of the busiest one. */
function Columns(props: { flow: Flow }) {
  const parts = useParts()
  const { deco, snap } = parts
  let root!: HTMLDivElement
  // An estimate for the first picture. A panel beside the page and a scroll bar also take their room.
  const [width, setWidth] = createSignal(untrack(deco.width) - PAGE_PADDING)
  onSettled(() => {
    const observer = new ResizeObserver(([entry]) => void setWidth(entry.contentRect.width))
    observer.observe(root)
    return () => observer.disconnect()
  })
  const plan = createMemo(() =>
    planColumns({
      width: width(),
      decos: props.flow.decos.map(({ deco: it }) => ({ key: it.key, parent: it.parent, online: it.unit.online })),
      accessPoint: parts.accessPoint(),
      internet: snap().internet,
    }),
  )
  /** The speed of the Deco at the far end. */
  const speed = (to: string | null) => {
    const it = props.flow.decos.find((group) => group.key === to)?.deco
    return it?.unit.online && it.down !== null && it.down >= 0 ? rateLabel(it.down) : ""
  }
  const highEnough = createMediaQuery("(min-height: 800px)")
  /** A short list shows everything at once, if the window is high enough. */
  const roomy = () => highEnough() && isShort(props.flow)

  const Devices = (it: { group: Group; label?: string; class?: string }) => {
    const fold = createFold(() => it.group, roomy)
    return (
      <ul class={it.class} aria-label={it.label}>
        <For each={fold.shown()} keyed={clientKey}>
          {(client) => {
            const rate = () => deviceRate(client())
            const up = () => deviceUp(client())
            return (
              <li>
                <button
                  type="button"
                  class="device"
                  data-quiet={rate().quiet ? "" : undefined}
                  data-dim={parts.dim(client())}
                  aria-label={deviceSpeech(client())}
                  {...parts.deviceButton(client)}
                >
                  <Name text={clientName(client())} />
                  <span class="rate">{rate().text}</span>
                  <small class="link">{connLabel(client().interface)}</small>
                  <small class="up">{up() && `${up()} up`}</small>
                  <Bar client={client()} busiest={props.flow.busiest} />
                </button>
              </li>
            )
          }}
        </For>
        <Show when={fold.folds()}>
          <li>
            <button type="button" class="device more" {...fold.button}>
              <span>{fold.text()}</span>
            </button>
          </li>
        </Show>
        <Show when={fold.shown().length === 0 && !fold.folds()}>
          <li>
            <p class="device more">No devices</p>
          </li>
        </Show>
      </ul>
    )
  }

  return (
    <div
      ref={root}
      class="columns"
      data-tight={plan().tight ? "" : undefined}
      style={{ "--rise": `${plan().rise}px`, "--column": `${plan().column}px`, "--gap": `${plan().gap}px` } as JSX.CSSProperties}
    >
      <svg class="wires" height="100" aria-hidden="true">
        <For each={plan().wires} keyed={false}>
          {(it) => <path d={it().path} data-kind={it().kind} />}
        </For>
        <For each={plan().wires} keyed={false}>
          {(it) => (
            <Show when={it().label}>
              {(at) => (
                <text x={at().x} y={at().y + 4}>
                  {speed(it().to)}
                </text>
              )}
            </Show>
          )}
        </For>
      </svg>
      <ul aria-label="Network">
        <li class="column" style={{ width: `${plan().lead}px` }}>
          <button
            type="button"
            class="column-head"
            data-lead
            aria-label={`Internet, ${parts.internet().toLowerCase()}`}
            onClick={() => deco.settingsPage.goTo("internet")}
          >
            <div class="node" data-kind={parts.down() ? "bad" : undefined}>
              <IconInternet size={19} />
            </div>
            <span>
              <b>Internet</b>
              <small class={parts.down() ? "bad-text" : "muted"}>{parts.internet()}</small>
            </span>
          </button>
        </li>
        <Show when={parts.accessPoint()}>
          <li class="column" style={{ width: `${plan().lead}px` }}>
            <button type="button" class="column-head" data-lead onClick={() => deco.settingsPage.goTo("router")}>
              <div class="node" data-kind="router">
                <IconRouter size={19} />
              </div>
              <span>
                <b>Router</b>
              </span>
            </button>
          </li>
        </Show>
        <For
          each={props.flow.decos}
          keyed={(it) => it.key}
          fallback={
            <li class="column muted">
              <p class="leading-10">{parts.noDecos()}</p>
            </li>
          }
        >
          {(group) => (
            <li class="column" data-deco>
              <button type="button" class="column-head" aria-label={parts.decoSpeech(group())} {...parts.decoButton(group)}>
                <div class="node" data-kind={group().deco.unit.online ? "deco" : "off"}>
                  <DecoIcon model={group().deco.unit.model} off={!group().deco.unit.online} size={26} />
                </div>
                <span>
                  <Name text={decoName(group().deco.unit)} />
                  <Caption group={group()} short={plan().column + plan().gap < 200} />
                </span>
              </button>
              <Show when={snap().clients_reported}>
                <Devices group={group()} />
              </Show>
            </li>
          )}
        </For>
      </ul>
      <Show when={props.flow.loose.top.length + props.flow.loose.rest.length > 0}>
        <h2 class="mt-7.5 mb-1 text-name">Deco not reported</h2>
        <Devices group={props.flow.loose} label="Deco not reported" class="loose" />
      </Show>
    </div>
  )
}

/** One step per level: does the line of that level go on below this row? Null is a step without a line. */
const Guides = (props: { lines: (boolean | null)[] }) => (
  <For each={props.lines} keyed={false}>
    {(goesOn, i) => (
      <span
        class="guide"
        aria-hidden="true"
        data-line={
          goesOn() === null ? undefined : i === props.lines.length - 1 ? (goesOn() ? "branch" : "end") : goesOn() ? "through" : undefined
        }
      />
    )}
  </For>
)

/** The same order, top to bottom, with one line per device. Every phone shows this. */
function Tree(props: { flow: Flow }) {
  const parts = useParts()
  const { deco, snap } = parts

  /** `lines` are those of the Deco. `goesOn` is true when a Deco hangs below the last device. */
  const Devices = (it: { group: Group; lines: boolean[]; goesOn: boolean; loose?: boolean }) => {
    const fold = createFold(() => it.group, () => false)
    const lines = (last: boolean) => (it.loose ? [null] : [...it.lines, !last || it.goesOn])
    return (
      <>
        <For each={fold.shown()} keyed={clientKey}>
          {(client, i) => {
            const rate = () => deviceRate(client())
            return (
              <li>
                <button
                  type="button"
                  class="tree-row"
                  data-quiet={rate().quiet ? "" : undefined}
                  data-dim={parts.dim(client())}
                  aria-label={deviceSpeech(client())}
                  {...parts.deviceButton(client)}
                >
                  <span class="name">
                    <Guides lines={lines(i() === fold.shown().length - 1 && !fold.folds())} />
                    <Dynamic component={deviceIcon(client().kind)} />
                    <Name text={clientName(client())} />
                  </span>
                  <span class="muted wide">{connLabel(client().interface) || NOT_REPORTED}</span>
                  <span class="muted wide">{client().ip || NOT_REPORTED}</span>
                  <span class="down">
                    <Bar client={client()} busiest={props.flow.busiest} />
                    {rate().text}
                  </span>
                  <span class="up wide">{rate().quiet ? "—" : rateLabel(client().up_kbps)}</span>
                </button>
              </li>
            )
          }}
        </For>
        <Show when={fold.folds()}>
          <li>
            <button type="button" class="tree-row" {...fold.button}>
              <span class="name">
                <Guides lines={lines(true)} />
                <IconChevronDown class={fold.isOpen() ? "rotate-180" : undefined} />
                <small>{fold.text()}</small>
              </span>
            </button>
          </li>
        </Show>
        <Show when={fold.shown().length === 0 && !fold.folds()}>
          <li class="tree-row">
            <span class="name">
              <Guides lines={lines(true)} />
              <small>No devices</small>
            </span>
          </li>
        </Show>
      </>
    )
  }

  const Branch = (it: { group: DecoGroup }) => {
    const unit = () => it.group.deco.unit
    const next = () => props.flow.decos.filter((other) => other.deco.parent === it.group.key)
    /** At the deepest level the Decos behind this one stand below it, not further in. */
    const goesOn = () => next().some((other) => other.deco.level > it.group.deco.level)
    const rate = (kbps: number | null) => (kbps === null ? NOT_REPORTED : rateLabel(kbps))
    return (
      <li>
        <button type="button" class="tree-row" data-deco aria-label={parts.decoSpeech(it.group)} {...parts.decoButton(() => it.group)}>
          <span class="name">
            <Guides lines={it.group.deco.lines} />
            <DecoIcon model={unit().model} off={!unit().online} size={21} />
            <span class="both">
              <Name text={decoName(unit())} />
              <Caption group={it.group} short={deco.width() <= 400} />
            </span>
          </span>
          <span class="muted wide">{unit().model || NOT_REPORTED}</span>
          <span class="muted wide">{unit().ip || NOT_REPORTED}</span>
          <span class={["down", { "warn-text": !unit().online }]}>
            <Show when={unit().online} fallback="Offline">
              <b>{rate(it.group.deco.down)}</b>
            </Show>
          </span>
          <span class="up wide">{unit().online && it.group.deco.up !== null ? rateLabel(it.group.deco.up) : "—"}</span>
        </button>
        <Show when={snap().clients_reported || next().length > 0}>
          <ul>
            <Show when={snap().clients_reported}>
              <Devices group={it.group} lines={it.group.deco.lines} goesOn={goesOn()} />
            </Show>
            <For each={next()} keyed={(other) => other.key}>
              {(other) => <Branch group={other()} />}
            </For>
          </ul>
        </Show>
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
          <button
            type="button"
            class="tree-row"
            data-deco
            aria-label={`Internet, ${parts.internet().toLowerCase()}`}
            onClick={() => deco.settingsPage.goTo("internet")}
          >
            <span class="name">
              <IconInternet size={18} />
              <span class="both">
                <b>Internet</b>
                <small class={parts.down() ? "bad-text" : undefined}>{parts.internet()}</small>
              </span>
            </span>
            <span class="wide" />
            <span class="muted wide">{parts.accessPoint() ? "" : addressIn(snap().wan)}</span>
          </button>
        </li>
        <Show when={parts.accessPoint()}>
          <li>
            <button type="button" class="tree-row" data-deco onClick={() => deco.settingsPage.goTo("router")}>
              <span class="name">
                <Guides lines={[false]} />
                <IconRouter size={18} class="router-icon" />
                <b>Router</b>
              </span>
            </button>
          </li>
        </Show>
        <For
          each={props.flow.decos.filter((it) => it.deco.parent === null)}
          keyed={(it) => it.key}
          fallback={<li class="muted py-3">{parts.noDecos()}</li>}
        >
          {(group) => <Branch group={group()} />}
        </For>
        <Show when={props.flow.loose.top.length + props.flow.loose.rest.length > 0}>
          <li>
            <h2 class="mt-5 mb-1 text-name">Deco not reported</h2>
            <ul>
              <Devices group={props.flow.loose} lines={[]} goesOn={false} loose />
            </ul>
          </li>
        </Show>
      </ul>
    </div>
  )
}
