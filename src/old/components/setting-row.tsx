import { createSignal, Show } from "solid-js"
import type { Setting } from "~/bindings/Setting"
import type { SettingChange } from "~/bindings/SettingChange"
import { ConfirmDialog } from "~/old/components/confirm-dialog"
import { ScrollRegion } from "~/old/components/scroll-region"
import { SwitchRow } from "~/old/components/switch-row"
import { Button } from "~/old/components/ui/button"
import { isAccessPoint } from "~/lib/mode"
import { SETTINGS } from "~/lib/settings"
import { useDeco } from "~/old/state"

/**
 * The row of a router setting with its switch and all that a change can lead to. An access
 * point has no row for what it does not do, unless a change still waits for the user there.
 */
export function SettingRow(props: { setting: Setting; value: string }) {
  const { settings, snapshot } = useDeco()
  const about = () => SETTINGS[props.setting]
  /** The question before a change that interrupts Wi-Fi. */
  const [asks, setAsks] = createSignal<boolean | null>(null)

  const pressed = () => {
    const it = settings.pressed()
    return it?.setting === props.setting ? it : null
  }
  /** The last change, unless it ended well. */
  const open = () => {
    const it = settings.change()
    return it && it.stage !== "done" ? it : null
  }
  const own = () => {
    const it = open()
    return it?.setting === props.setting ? it : null
  }
  /** On its way: just pressed, or sent and not read back yet. */
  const underway = () => pressed() ?? (own()?.stage === "checking" ? own() : null)
  const waits = () => {
    const it = open()
    return it !== null && it.stage !== "refused"
  }
  const remark = (it: { setting: Setting; text: string } | null) => (it?.setting === props.setting ? it.text : "")

  /** Nothing when all is well: the switch shows the result. */
  const note = () => {
    if (pressed()) return undefined
    const problem = remark(settings.problem())
    if (problem) return <p class="text-destructive">{problem}</p>
    const change = own()
    if (change) {
      return (
        <Result
          change={change}
          label={about().label}
          onChecked={() => void settings.checked(change.setting, change.since_ms)}
        />
      )
    }
    const one = settings.one(props.setting)
    const other = waits() && one?.on != null ? open() : null
    if (other) return <Caption text={`Waits for the result of the last change: ${SETTINGS[other.setting].label}.`} />
    if (one?.refusal) return <Caption text={one.refusal} />
  }

  const press = (on: boolean) => {
    if (about().warning) setAsks(on)
    else void settings.press(props.setting, on)
  }
  const turn = () => (asks() ? "Turn on" : "Turn off")

  return (
    <Show when={!about().routerOnly || !isAccessPoint(snapshot()) || own()}>
      <SwitchRow
        label={about().label}
        value={props.value}
        setting={about().name}
        on={underway()?.on ?? settings.one(props.setting)?.on ?? null}
        saving={underway() !== null}
        blocked={!underway() && (waits() || settings.pressed() !== null)}
        onChange={press}
        note={
          <>
            <div role="status" class={["grid gap-3", note() && "pb-3"]}>
              <Show when={remark(settings.done())}>{(text) => <p class="sr-only">{text()}</p>}</Show>
              {note()}
            </div>
            <Show when={about().warning}>
              {(warning) => (
                <ConfirmDialog
                  open={asks() !== null}
                  title={`${turn()} ${about().name}?`}
                  text={warning()}
                  confirm={turn()}
                  onClose={() => setAsks(null)}
                  onConfirm={() => void settings.press(props.setting, asks() === true)}
                />
              )}
            </Show>
          </>
        }
      />
    </Show>
  )
}

function Caption(props: { text: string }) {
  return <p class="max-w-prose text-caption text-muted-foreground">{props.text}</p>
}

function Result(props: { change: SettingChange; label: string; onChecked: () => void }) {
  return (
    <>
      <p class={props.change.stage === "checking" ? undefined : "text-destructive"}>{props.change.text}</p>
      <Show when={props.change.stage === "unclear"}>
        <p>
          No other change is sent until you confirm that you have checked “{props.label}”, for example in the TP-Link
          Deco app.
        </p>
        <Show when={props.change.before}>
          <Values label="Before the change" text={props.change.before} />
          <Values label="What was sent" text={props.change.wanted} />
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

function Values(props: { label: string; text: string }) {
  return (
    <div class="min-w-0">
      <p class="mb-1 text-caption text-muted-foreground">{props.label}</p>
      <ScrollRegion label={props.label} class="max-h-80 overflow-auto rounded-md border border-border">
        <pre class="p-3 font-mono text-caption">{props.text}</pre>
      </ScrollRegion>
    </div>
  )
}
