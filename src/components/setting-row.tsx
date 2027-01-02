import { Match, Show, Switch } from "solid-js"
import type { Setting } from "~/bindings/Setting"
import { SwitchRow } from "~/components/change"
import { Copyable } from "~/components/copy-button"
import { IconChevronRight } from "~/components/icons"
import { ValueRow } from "~/components/parts"
import { EcoRow, GuestRows, MloRows, QosRow } from "~/components/wifi-rows"
import { SETTINGS } from "~/lib/setting-names"
import type { Row } from "~/lib/settings-rows"
import { type Sub, useDeco } from "~/state"

/** A row of Settings: a value, a list that opens, or a value with a switch. C-05, C-23. */
export function SettingRow(props: { row: Row }) {
  return (
    <Show when={opens(props.row)} fallback={<PlainRow row={props.row} />}>
      {(page) => <PageRow row={props.row} page={page()} />}
    </Show>
  )
}

function opens(row: Row): Sub | null {
  if (row.list) return { kind: "list", list: row.list }
  return row.apps ? { kind: "apps" } : null
}

function PageRow(props: { row: Row; page: Sub }) {
  const deco = useDeco()
  const opener = () => `list-${props.row.id}`
  return (
    <button
      type="button"
      class="row"
      data-row={props.row.id}
      data-opener={opener()}
      onClick={() => deco.openSub(props.page, opener())}
    >
      <span>{props.row.label}</span>
      <span class="value">
        <bdi>{props.row.value}</bdi>
        <IconChevronRight size={16} />
      </span>
    </button>
  )
}

function PlainRow(props: { row: Row }) {
  return (
    <dl>
      <Switch
        fallback={
          <ValueRow id={props.row.id} label={props.row.label} caption={props.row.caption}>
            <Show when={props.row.copy} fallback={<Value text={props.row.value} />}>
              {(copy) => <Copyable text={props.row.value} copy={copy()} label={props.row.label} />}
            </Show>
          </ValueRow>
        }
      >
        <Match when={props.row.setting}>{(setting) => <SettingSwitch row={props.row} setting={setting()} />}</Match>
        <Match when={props.row.control === "guest"}>
          <GuestRows row={props.row} />
        </Match>
        <Match when={props.row.control === "mlo"}>
          <MloRows row={props.row} />
        </Match>
        <Match when={props.row.control === "eco"}>
          <EcoRow row={props.row} />
        </Match>
        <Match when={props.row.control === "qos"}>
          <QosRow row={props.row} />
        </Match>
      </Switch>
    </dl>
  )
}

const Value = (props: { text: string }) => <bdi class="whitespace-pre-line">{props.text}</bdi>

/** One press sends at most one change, with the answer that is on the page. */
function SettingSwitch(props: { row: Row; setting: Setting }) {
  const deco = useDeco()
  const one = () => deco.settings.one(props.setting)
  return (
    <SwitchRow
      spot={props.setting}
      label={props.row.label}
      value={props.row.value}
      on={deco.past() ? null : (one()?.on ?? null)}
      reason={one()?.refusal ?? ""}
      warning={SETTINGS[props.setting].warning}
      onSend={(to) => deco.settings.press(props.setting, to)}
    />
  )
}
