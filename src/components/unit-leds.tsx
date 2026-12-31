import { createEffect, createSignal, Show } from "solid-js"
import type { LightChange } from "~/bindings/LightChange"
import type { LightState } from "~/bindings/LightState"
import { ScrollRegion } from "~/components/scroll-region"
import { SwitchRow } from "~/components/switch-row"
import { Button } from "~/components/ui/button"
import { clearChange, lightState, setNightMode } from "~/lib/backend"
import { useDeco } from "~/state"

/** The row of the unit LEDs, with a switch for their night mode. One press sends one change. */
export function UnitLeds() {
  const deco = useDeco()
  const [state, setState] = createSignal<LightState | null>(null)
  const [problem, setProblem] = createSignal("")
  const [said, setSaid] = createSignal("")
  /** Where the user put the switch, until the result is known. */
  const [wanted, setWanted] = createSignal<boolean | null>(null)

  let latest = 0
  const refresh = async () => {
    const mine = ++latest
    try {
      const next = await lightState()
      if (mine === latest) setState(next)
    } catch (error) {
      if (mine === latest) setProblem(String(error))
    }
  }
  // Something new can only be known when a new snapshot arrives.
  createEffect(deco.snapshot, () => void refresh())

  const run = async (command: () => Promise<void>) => {
    setProblem("")
    setSaid("")
    try {
      await command()
    } catch (error) {
      setProblem(String(error))
    }
    await refresh()
  }
  const change = () => state()?.change ?? null
  const press = async (on: boolean) => {
    setWanted(on)
    await run(() => setNightMode(on, state()?.reply ?? ""))
    setWanted(null)
    if (change()?.stage === "done") setSaid(change()?.text ?? "")
  }

  /** Nothing when all is well: the switch shows the result. */
  const note = () => {
    if (wanted() !== null) return undefined
    const it = change()
    if (problem()) return <p class="text-destructive">{problem()}</p>
    if (it && it.stage !== "done") return <Result change={it} onChecked={() => void run(() => clearChange(it.since_ms))} />
    if (state()?.refusal) return <p class="text-xs text-muted-foreground">{state()?.refusal}</p>
  }

  return (
    <SwitchRow
      label="Unit LEDs"
      value={deco.snapshot().led_schedule}
      setting="Night mode of the unit LEDs"
      on={wanted() ?? state()?.night_mode ?? null}
      saving={wanted() !== null}
      blocked={["checking", "unclear"].includes(change()?.stage ?? "")}
      onChange={(on) => void press(on)}
      note={
        <div role="status" class={["grid gap-3", note() && "pb-3"]}>
          <Show when={said()}>
            <p class="sr-only">{said()}</p>
          </Show>
          {note()}
        </div>
      }
    />
  )
}

function Result(props: { change: LightChange; onChecked: () => void }) {
  return (
    <>
      <p class={props.change.stage === "checking" ? undefined : "text-destructive"}>{props.change.text}</p>
      <Show when={props.change.stage === "unclear"}>
        <p>
          No other change is sent until you confirm that you have checked the light, for example in the TP-Link Deco app.
        </p>
        <Show when={props.change.before}>
          <Values label="Before the change" text={props.change.before} />
          <Values label="What was sent" text={props.change.wanted} />
        </Show>
        <div>
          <Button variant="outline" onClick={() => props.onChecked()}>
            I have checked the light
          </Button>
        </div>
      </Show>
    </>
  )
}

function Values(props: { label: string; text: string }) {
  return (
    <div class="min-w-0">
      <p class="mb-1 text-xs text-muted-foreground">{props.label}</p>
      <ScrollRegion label={props.label} class="max-h-80 overflow-auto rounded-md border border-border">
        <pre class="p-3 font-mono text-xs/4">{props.text}</pre>
      </ScrollRegion>
    </div>
  )
}
