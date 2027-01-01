import { createMemo, For, Show } from "solid-js"
import type { UiUnit } from "~/bindings/UiUnit"
import { ChoiceList } from "~/old/components/choice-list"
import { IconDeco } from "~/old/components/icons"
import {
  EmptyLine,
  Figure,
  Figures,
  Rates,
  RouterText,
  Row,
  SectionHeading,
  Sections,
  ValueRow,
  Values,
} from "~/old/components/parts"
import { SettingRow } from "~/old/components/setting-row"
import { SplitView } from "~/old/components/split-view"
import { Badge } from "~/old/components/ui/badge"
import { Button } from "~/old/components/ui/button"
import { cpuLabel, memoryLabel, rateLabel, unitTitle } from "~/lib/format"
import {
  ALL,
  clientCount,
  connectedThrough,
  firmwareLabel,
  firmwareName,
  unitKey,
  unitRates,
  unitsSummary,
  updateLabel,
} from "~/lib/units"
import { useDeco } from "~/old/state"

export function Units() {
  const deco = useDeco()
  return <SplitView label="Details" item={deco.place().item ?? ALL} list={<UnitList />} detail={<Detail />} />
}

function UnitList() {
  const deco = useDeco()
  const snap = deco.snapshot
  return (
    <div class={deco.phone() ? undefined : "pt-3"}>
      <ChoiceList<UiUnit | null>
        label="Deco units"
        items={[null, ...snap().units]}
        itemKey={(unit) => (unit ? unitKey(unit) : ALL)}
        chosen={deco.place().item ?? ALL}
      >
        {(unit) => (
          <Show when={unit()} fallback={<AllRow />}>
            {(it) => <UnitRow unit={it()} />}
          </Show>
        )}
      </ChoiceList>
      <Show when={snap().units.length === 0}>
        <p class={["py-3 text-muted-foreground", !deco.phone() && "px-3"]}>
          {snap().units_reported ? "No Deco units are connected to this network." : "Not reported"}
        </p>
      </Show>
      <Show when={snap().units.some((unit) => unitRates(snap(), unit).summed)}>
        <p class={["py-3 text-caption text-muted-foreground", !deco.phone() && "px-3"]}>
          Satellites that report no speed show the sum of their clients.
        </p>
      </Show>
    </div>
  )
}

function AllRow() {
  const deco = useDeco()
  return (
    <>
      <IconDeco class="text-muted-foreground" />
      <span class="min-w-0 flex-1">
        <span class="block font-medium group-aria-selected:font-semibold">All Decos</span>
        <span class="block text-caption text-muted-foreground">{unitsSummary(deco.snapshot())}</span>
      </span>
    </>
  )
}

const INDENT = ["", "ml-4", "ml-8", "ml-12", "ml-16"]

function UnitRow(props: { unit: UiUnit }) {
  const snap = useDeco().snapshot
  const rates = () => unitRates(snap(), props.unit)
  return (
    <>
      <IconDeco class={["text-muted-foreground", INDENT[Math.min(props.unit.depth, INDENT.length - 1)]].join(" ")} />
      <span class="min-w-0 flex-1">
        {/* As in the list of clients: a badge never takes the room of the name. */}
        <span class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
          <RouterText
            text={unitTitle(props.unit.nickname, props.unit.main)}
            class={["max-w-max min-w-0 flex-[1_1_5rem] font-medium group-aria-selected:font-semibold", !props.unit.online && "text-muted-foreground"]
              .filter(Boolean)
              .join(" ")}
          />
          <Show when={props.unit.main}>
            <Badge>Main</Badge>
          </Show>
          <Show when={!props.unit.online || props.unit.need_upgrade}>
            <Badge variant="warn">{props.unit.online ? "Update available" : "Offline"}</Badge>
          </Show>
        </span>
        <RouterText
          text={[props.unit.model, props.unit.ip].filter(Boolean).join(" · ") || "Not reported"}
          class="text-caption text-muted-foreground"
        />
      </span>
      <Show when={props.unit.online}>
        <Rates down={rates().down} up={rates().up} />
      </Show>
    </>
  )
}

function Detail() {
  const deco = useDeco()
  /** Keeps the last values of a Deco that left the network. */
  const shown = createMemo<UiUnit | undefined>((last) => {
    const key = deco.place().item
    const unit = deco.snapshot().units.find((it) => unitKey(it) === key)
    return unit ?? (last && unitKey(last) === key ? last : undefined)
  })
  return (
    <Show when={shown()} fallback={<AllDetail />}>
      {(unit) => <UnitDetail unit={unit()} />}
    </Show>
  )
}

function UnitDetail(props: { unit: UiUnit }) {
  const deco = useDeco()
  const snap = deco.snapshot
  const rates = () => unitRates(snap(), props.unit)
  const rate = (kbps: number | null) => (kbps === null ? null : rateLabel(kbps))
  return (
    <Sections>
      <div>
        <h2 class="text-title font-semibold">
          <bdi class="block text-left wrap-anywhere">{unitTitle(props.unit.nickname, props.unit.main)}</bdi>
        </h2>
        <p class="text-muted-foreground">
          {props.unit.main ? "Main" : "Satellite"} · {props.unit.online ? "Online" : "Offline"}
        </p>
        <Show when={!snap().units.some((it) => unitKey(it) === unitKey(props.unit))}>
          <p class="text-muted-foreground">No longer reported by the Deco</p>
        </Show>
      </div>
      <div>
        <Figures>
          <Figure label="Download" value={rate(rates().down)} />
          <Figure label="Upload" value={rate(rates().up)} />
          <Figure label="CPU" value={cpuLabel(props.unit.cpu)} />
          <Figure label="RAM" value={memoryLabel(props.unit.mem)} />
        </Figures>
        <Show when={rates().summed}>
          <p class="mt-2 text-caption text-muted-foreground">
            This Deco reports no speed of its own. Download and Upload are the sum of its clients.
          </p>
        </Show>
      </div>
      <Values title="Connection">
        <ValueRow label="Connected through" value={connectedThrough(props.unit, snap().units)} />
        <Show when={!props.unit.main}>
          <ValueRow label="Wireless signal" value={props.unit.signal} />
        </Show>
        <Row label="Online clients">
          <span>{clientCount(snap(), props.unit) || "Not reported"}</span>
          <Show when={clientCount(snap(), props.unit)}>
            <Button
              variant="text"
              data-opener="show-clients"
              class="-my-px pointer-coarse:-my-3"
              onClick={() => deco.openClientsOf(props.unit.mac)}
            >
              Show clients
            </Button>
          </Show>
        </Row>
        <ValueRow label="IP address" value={props.unit.ip} copy={props.unit.ip} />
        <ValueRow label="MAC address" value={props.unit.mac} copy={props.unit.mac} />
      </Values>
      <Values title="Hardware and firmware">
        <ValueRow label="Model" value={props.unit.model} />
        <ValueRow label="Hardware" value={props.unit.hardware} />
        <ValueRow label="Firmware" value={props.unit.firmware} />
        <ValueRow
          label="Update"
          value={updateLabel(props.unit)}
          caption={props.unit.need_upgrade ? "Install it from the TP-Link Deco app." : undefined}
        />
      </Values>
    </Sections>
  )
}

function AllDetail() {
  const snap = useDeco().snapshot
  return (
    <Sections>
      <h2 class="text-title font-semibold">All Decos</h2>
      <Values title="Mesh">
        <ValueRow label="Wireless backhaul" value={snap().wireless_link} />
        <SettingRow setting="night_mode" value={snap().led_schedule} />
        <ValueRow label="System time" value={snap().timezone} />
      </Values>
      <Values title="Maintenance">
        <ValueRow label="Auto-update" value={snap().auto_update} />
        <ValueRow label="Scheduled reboot" value={snap().reboot_schedule} />
      </Values>
      <section class="min-w-0">
        <SectionHeading title="Firmware" />
        <Show
          when={snap().firmware_reported && snap().firmware_list.length > 0}
          fallback={<EmptyLine text="Not reported" />}
        >
          <dl>
            <For each={snap().firmware_list} keyed={false}>
              {(it) => <ValueRow label={firmwareName(it())} value={firmwareLabel(it())} />}
            </For>
          </dl>
        </Show>
      </section>
    </Sections>
  )
}
