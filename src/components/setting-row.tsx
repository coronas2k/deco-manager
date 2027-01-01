import type { JSX } from "@solidjs/web"
import { createSignal, Show } from "solid-js"
import type { Setting } from "~/bindings/Setting"
import type { SettingChange } from "~/bindings/SettingChange"
import { Copyable } from "~/components/copy-button"
import { IconChevronRight } from "~/components/icons"
import { Question, ValueRow } from "~/components/parts"
import { ScrollRegion } from "~/components/scroll-region"
import { Button } from "~/components/ui/button"
import { Switch } from "~/components/ui/switch"
import { SETTINGS } from "~/lib/setting-names"
import type { ListId, Row } from "~/lib/settings-rows"
import { type Deco, useDeco } from "~/state"

/** The last change, unless it ended well. An access point keeps the row of this setting. */
export function openChange(settings: Deco["settings"]): SettingChange | null {
  const change = settings.change()
  return change && change.stage !== "done" ? change : null
}

/** A row of Settings: a value, a list that opens, or a value with a switch. C-05, C-23. */
export function SettingRow(props: { row: Row }) {
  return (
    <Show when={props.row.list} fallback={<PlainRow row={props.row} />}>
      {(list) => <ListRow row={props.row} list={list()} />}
    </Show>
  )
}

function ListRow(props: { row: Row; list: ListId }) {
  const deco = useDeco()
  const opener = () => `list-${props.list}`
  return (
    <button
      type="button"
      class="row"
      data-row={props.row.id}
      data-opener={opener()}
      onClick={() => deco.openSub({ kind: "list", list: props.list }, opener())}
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
      <Show
        when={props.row.setting}
        fallback={
          <ValueRow id={props.row.id} label={props.row.label} caption={props.row.caption}>
            <Show when={props.row.copy} fallback={<Value text={props.row.value} />}>
              {(copy) => <Copyable text={props.row.value} copy={copy()} label={props.row.label} />}
            </Show>
          </ValueRow>
        }
      >
        {(setting) => <SwitchRow row={props.row} setting={setting()} />}
      </Show>
    </dl>
  )
}

const Value = (props: { text: string }) => <bdi class="whitespace-pre-line">{props.text}</bdi>

/** One press sends at most one change, with the answer that is on the page. What stands below the label tells how far it is. */
function SwitchRow(props: { row: Row; setting: Setting }) {
  const deco = useDeco()
  const { settings } = deco
  const about = () => SETTINGS[props.setting]
  const id = () => `setting-${props.setting}`
  /** What the question is about. It stays the same when the Deco reports another value meanwhile. */
  const [wanted, setWanted] = createSignal<boolean | null>(null)

  const one = () => settings.one(props.setting)
  /** Null when there is no switch: the setting was not read, cannot be changed, or the data is old. */
  const on = () => (deco.past() ? null : (one()?.on ?? null))
  const word = () => (on() ? "On" : "Off")

  const change = () => openChange(settings)
  const own = () => {
    const it = change()
    return it?.setting === props.setting ? it : null
  }
  /** Sent without a clear result. Until there is one, no other change goes out. */
  const waits = () => {
    const it = change()
    return it !== null && it.stage !== "refused" ? it : null
  }
  const underway = () =>
    own()?.stage === "checking" ? "Checking…" : settings.pressed()?.setting === props.setting ? "Sending…" : ""
  const blocked = () => waits() !== null || settings.pressed() !== null

  const confirmed = () => {
    const last = settings.change()
    const here = settings.done()?.setting === props.setting && last?.setting === props.setting
    return here && last.stage === "done" && last.on === on() ? `${word()}, confirmed by the Deco` : ""
  }
  /** A value that says more than the switch, such as the hours of the night mode. */
  const more = () => (on() === null || ["On", "Off", "Not reported"].includes(props.row.value) ? "" : props.row.value)

  const send = (to: boolean) => {
    if (!blocked() && on() !== null) void settings.press(props.setting, to)
  }
  const press = () => {
    if (blocked() || on() === null) return
    if (!about().warning) return send(!on())
    setWanted(!on())
    deco.ask(id())
  }

  const problem = () => {
    const it = settings.problem()
    return it?.setting === props.setting && !settings.pressed() ? it.text : ""
  }
  /** Why the switch takes no press, or why there is none. */
  const reason = () => {
    const other = waits()
    if (other && !own() && one()?.on != null) {
      return `Waits for the result of the last change: ${SETTINGS[other.setting].label}.`
    }
    return own() ? "" : (one()?.refusal ?? "")
  }
  const result = () => (settings.pressed() ? null : own())
  const hasNotes = () => Boolean(problem() || result() || reason())

  return (
    <div class="row setting" data-row={props.row.id}>
      <dt class="min-w-0 flex-1">
        {props.row.label}
        <small role="status">{on() === null ? "" : underway() || confirmed() || more()}</small>
      </dt>
      <dd class={on() === null ? "value max-w-[55%]" : "flex"}>
        <Show when={on() !== null} fallback={<Value text={props.row.value} />}>
          <Switch
            aria-label={props.row.label}
            data-opener={id()}
            aria-busy={underway() ? "true" : undefined}
            // Not `disabled`: the switch keeps the focus while the change is on its way.
            aria-disabled={blocked() ? "true" : undefined}
            class={blocked() && !underway() ? "opacity-50" : undefined}
            checked={on() === true}
            // The switch moves only when the Deco reports the new value.
            onCheckedChange={(_, details) => {
              details.cancel()
              press()
            }}
          >
            {word()}
          </Switch>
        </Show>
      </dd>
      <Show when={on() !== null && wanted() !== null && deco.question() === id()}>
        <dd class="basis-full">
          <Question
            text={about().warning ?? ""}
            action={`Turn ${wanted() ? "on" : "off"} ${props.row.label.toLowerCase()}`}
            cancel={`Keep it ${wanted() ? "off" : "on"}`}
            onAction={() => {
              const to = wanted() === true
              deco.cancelQuestion()
              send(to)
            }}
          />
        </dd>
      </Show>
      {/* Always there, so that a screen reader hears what comes. */}
      <dd class={hasNotes() ? "min-w-0 basis-full" : "sr-only"}>
        <div role="status" class="grid gap-3">
          <Show when={problem()}>{(text) => <p class="bad-text">{text()}</p>}</Show>
          <Show when={result()}>
            {(it) => (
              <Result
                change={it()}
                label={props.row.label}
                onChecked={() => void settings.checked(it().setting, it().since_ms)}
              />
            )}
          </Show>
          <Show when={reason()}>{(text) => <p class="muted text-caption">{text()}</p>}</Show>
        </div>
      </dd>
    </div>
  )
}

/** A change that the Deco refused, or whose result is not clear (yet). */
function Result(props: { change: SettingChange; label: string; onChecked: () => void }) {
  return (
    <>
      <p class={props.change.stage === "checking" ? undefined : "bad-text"}>{props.change.text}</p>
      <Show when={props.change.stage === "unclear"}>
        <p>
          No other change is sent until you confirm that you have checked “{props.label}”, for example in the TP-Link
          Deco app.
        </p>
        <Show when={props.change.before}>
          <Answer label="Before the change">{props.change.before}</Answer>
          <Answer label="What was sent">{props.change.wanted}</Answer>
        </Show>
        <div>
          <Button variant="outline" onClick={() => props.onChecked()}>
            I have checked it
          </Button>
        </div>
      </Show>
    </>
  )
}

const Answer = (props: { label: string; children: JSX.Element }) => (
  <div class="min-w-0">
    <p class="muted mb-1 text-caption">{props.label}</p>
    <ScrollRegion label={props.label} class="max-h-80 overflow-auto rounded-md border border-border">
      <pre class="p-3 font-mono text-code">{props.children}</pre>
    </ScrollRegion>
  </div>
)
