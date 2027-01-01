import { For, Show } from "solid-js"
import { IconNext } from "~/components/icons"
import { Log } from "~/components/log"
import { Question, ValueRow } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { RadioGroup, RadioGroupItem } from "~/components/ui/radio-group"
import { Switch } from "~/components/ui/switch"
import { DONE_BY_ROUTER, type Setting } from "~/data"
import { type Look, useFlow } from "~/state"

const LOOKS: [Look, string][] = [["system", "System"], ["light", "Light"], ["dark", "Dark"]]
/** What the state "Some values not read" leaves out. */
const MISSING = ["UPnP", "Address reservations"]

export function Settings() {
  const flow = useFlow()
  const locked = () =>
    ({ paused: "Resume to change a setting.", old: "Refresh to change a setting." })[flow.ui.state as string] ??
    "Settings can be changed again when Deco is connected."
  return (
    <div class="page settings">
      <header>
        <h1>Settings</h1>
        <Show when={flow.past()}>
          <p class="muted mt-1">{locked()}</p>
        </Show>
      </header>
      <nav class="section-list" aria-label="Sections">
        <For each={flow.index()} keyed={([id]) => id}>
          {(it, i) => (
            <Button
              variant="item"
              aria-current={(flow.ui.section ? flow.ui.section === it()[0] : i() === 0) ? "true" : undefined}
              class="phone:min-h-9 phone:hit phone:border-border phone:px-3 phone:current:bg-transparent phone:current:text-muted-foreground pointer-coarse:min-h-12"
              onClick={() => flow.goToSection(it()[0])}
            >
              {it()[1]}
            </Button>
          )}
        </For>
      </nav>
      <div class="sections">
        <For each={flow.shownSections()} keyed={(it) => it.id}>
          {(it) => (
            <section id={it().id}>
              <h2 tabindex="-1">{it().title}</h2>
              <For each={it().rows} keyed={(row) => row.label}>
                {(row) => <SettingRow setting={row()} />}
              </For>
            </section>
          )}
        </For>
        <Show when={flow.ap()}>
          <section id="router">
            <h2 tabindex="-1">Done by your router</h2>
            <p class="muted pb-2.5">This Deco works as an access point, so these are set in the router it is connected to.</p>
            <dl>
              <For each={DONE_BY_ROUTER}>{([label, value]) => <ValueRow label={label}>{value}</ValueRow>}</For>
            </dl>
          </section>
        </Show>
        <section id="this-app">
          <h2 tabindex="-1">This app</h2>
          <div class="row">
            <span id="appearance">Appearance</span>
            <RadioGroup
              aria-labelledby="appearance"
              value={flow.ui.look}
              onValueChange={(look) =>
                flow.setUi((d) => {
                  d.look = (look as Look | null) ?? "system"
                })
              }
            >
              <For each={LOOKS}>{([value, label]) => <RadioGroupItem value={value}>{label}</RadioGroupItem>}</For>
            </RadioGroup>
          </div>
          <button type="button" class="row" onClick={() => flow.show("about")}>
            <span>About Deco</span>
            <span class="value">
              Version 0.2.0
              <IconNext size={16} />
            </span>
          </button>
        </section>
        <section id="log" class="log-area">
          <h2 tabindex="-1">Log</h2>
          <Log />
        </section>
      </div>
    </div>
  )
}

function SettingRow(props: { setting: Setting }) {
  const flow = useFlow()
  const missing = () => flow.ui.state === "partial" && MISSING.includes(props.setting.label)
  const fact = () => (props.setting.key === undefined ? props.setting.value : props.setting.on ? "On" : "Off")
  return (
    <Show
      when={props.setting.key !== undefined && !flow.past() && !missing()}
      fallback={
        <dl>
          <ValueRow label={props.setting.label} note={props.setting.key === undefined ? undefined : props.setting.note}>
            {missing() ? "Not reported" : fact()}
          </ValueRow>
        </dl>
      }
    >
      <SwitchRow setting={props.setting as Extract<Setting, { key: string }>} />
    </Show>
  )
}

/** One press, one change. What stands below the name tells how far it is. */
function SwitchRow(props: { setting: Extract<Setting, { key: string }> }) {
  const flow = useFlow()
  const key = () => props.setting.key
  const word = () => (props.setting.on ? "On" : "Off")
  const saving = () => (flow.ui.saving?.key === key() ? flow.ui.saving.word : "")
  const note = () => saving() || (flow.ui.done.includes(key()) ? `${word()}, confirmed by the Deco` : (props.setting.note ?? ""))
  return (
    <div class="row">
      <span>
        {props.setting.label}
        <small role="status">{note()}</small>
      </span>
      <Switch
        aria-label={props.setting.label}
        aria-busy={saving() ? "true" : undefined}
        aria-disabled={flow.ui.saving ? "true" : undefined}
        checked={props.setting.on}
        // The switch moves only when the Deco reports the new value.
        onCheckedChange={(_, details) => {
          details.cancel()
          flow.change(props.setting)
        }}
      >
        {word()}
      </Switch>
      <Show when={flow.ui.question === key()}>
        <Question
          text={props.setting.ask ?? ""}
          action={`Turn ${props.setting.on ? "off" : "on"} ${props.setting.label.toLowerCase()}`}
          cancel={`Keep it ${word().toLowerCase()}`}
          onAction={() => flow.change(props.setting, true)}
        />
      </Show>
    </div>
  )
}
