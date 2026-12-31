import { createEffect, createSignal, Show } from "solid-js"
import type { LightChange } from "~/bindings/LightChange"
import type { LightState } from "~/bindings/LightState"
import { SectionHeading } from "~/components/parts"
import { ScrollRegion } from "~/components/scroll-region"
import { Button } from "~/components/ui/button"
import { clearChange, lightState, setNightMode } from "~/lib/backend"
import { useDeco } from "~/state"

/** Night mode of the status light. One press sends one change. Shows nothing until the light was read. */
export function NightMode() {
  const deco = useDeco()
  const [state, setState] = createSignal<LightState | null>(null)
  const [problem, setProblem] = createSignal("")
  const [busy, setBusy] = createSignal(false)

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
    setBusy(true)
    setProblem("")
    try {
      await command()
    } catch (error) {
      setProblem(String(error))
    }
    await refresh()
    setBusy(false)
  }
  const nightMode = () => state()?.night_mode ?? null
  const change = () => state()?.change ?? null
  const waits = () => ["checking", "unclear"].includes(change()?.stage ?? "")

  return (
    <Show when={(state()?.reply ?? null) !== null || change()}>
      <section class="grid min-w-0 gap-3">
        <SectionHeading title="Status light" />
        <Show when={nightMode() !== null} fallback={<Show when={state()?.refusal}>{(text) => <p>{text()}</p>}</Show>}>
          <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-2">
            <div>
              <p class="font-medium">Night mode</p>
              <p class="text-xs text-muted-foreground">
                {nightMode() ? "The lights go off during the saved hours." : "The lights stay on at night."}
              </p>
            </div>
            <Button
              variant="outline"
              disabled={busy() || waits()}
              onClick={() => void run(() => setNightMode(!nightMode(), state()?.reply ?? ""))}
            >
              {nightMode() ? "Turn night mode off" : "Turn night mode on"}
            </Button>
          </div>
        </Show>
        <div role="status" class="grid gap-3">
          <Show when={busy()}>
            <p>Working. This can take half a minute.</p>
          </Show>
          <Show when={problem()}>
            <p class="text-destructive">{problem()}</p>
          </Show>
          <Show when={!busy() && change()}>{(it) => <Result change={it()} />}</Show>
        </div>
        <Show when={!busy() && change()?.stage === "unclear"}>
          <div>
            <Button variant="outline" onClick={() => void run(() => clearChange(change()?.since_ms ?? 0))}>
              I have checked the light
            </Button>
          </div>
        </Show>
      </section>
    </Show>
  )
}

function Result(props: { change: LightChange }) {
  const unclear = () => props.change.stage === "unclear"
  return (
    <div class="grid gap-3">
      <p class={unclear() || props.change.stage === "refused" ? "text-destructive" : undefined}>{props.change.text}</p>
      <Show when={unclear()}>
        <p>
          No other change is sent until you confirm that you have checked the light, for example in the TP-Link Deco app.
        </p>
        <Show when={props.change.before}>
          <Values label="Before the change" text={props.change.before} />
          <Values label="What was sent" text={props.change.wanted} />
        </Show>
      </Show>
    </div>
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
