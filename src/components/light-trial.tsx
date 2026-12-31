import { createEffect, createSignal, Show } from "solid-js"
import type { LightChange } from "~/bindings/LightChange"
import type { LightState } from "~/bindings/LightState"
import { ConfirmDialog } from "~/components/confirm-dialog"
import { createCopy } from "~/components/copy-button"
import { EmptyLine, SectionHeading } from "~/components/parts"
import { ScrollRegion } from "~/components/scroll-region"
import { Segments } from "~/components/segments"
import { Button } from "~/components/ui/button"
import { allowChanges, clearChange, lightState, setNightMode } from "~/lib/backend"
import { useDeco } from "~/state"

const SWITCH = [
  { value: "off", label: "Off" },
  { value: "on", label: "On" },
] as const

/** Trial build only: night mode of the status light, the one change that this app can send. */
export function LightTrial() {
  const deco = useDeco()
  const [state, setState] = createSignal<LightState | null>(null)
  const [problem, setProblem] = createSignal("")
  const [busy, setBusy] = createSignal(false)
  /** What the user is asked about: the new value, and the answer it is based on. */
  const [asked, setAsked] = createSignal<{ on: boolean; seen: string } | null>(null)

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
  const waits = () => ["checking", "unclear"].includes(state()?.change?.stage ?? "")

  return (
    <section class="grid min-w-0 gap-3">
      <div>
        <SectionHeading title="Status light trial" />
        <p class="text-[0.8125rem]/[1.125rem] text-muted-foreground">
          This build can change one thing: night mode of the status light. It sends a change only when you press the button.
        </p>
      </div>
      <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-2">
        <div>
          <p class="font-medium">Allow changes</p>
          <p class="text-xs text-muted-foreground">Off at every start.</p>
        </div>
        <Segments
          label="Allow changes"
          name="allow-changes"
          choices={SWITCH}
          value={state()?.allowed ? "on" : "off"}
          onChange={(value) => void run(() => allowChanges(value === "on"))}
        />
      </div>
      <Show when={nightMode() !== null} fallback={<Show when={state()?.refusal}>{(text) => <p>{text()}</p>}</Show>}>
        <div>
          <Button
            variant="outline"
            disabled={busy() || waits() || !state()?.allowed}
            onClick={() => setAsked({ on: !nightMode(), seen: state()?.reply ?? "" })}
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
        <Show when={!busy() && state()?.change}>{(change) => <Result change={change()} />}</Show>
      </div>
      <Show when={!busy() && state()?.change?.stage === "unclear"}>
        <div>
          <Button variant="outline" onClick={() => void run(() => clearChange(state()?.change?.since_ms ?? 0))}>
            I have checked the light
          </Button>
        </div>
      </Show>
      <Answer text={state()?.reply ?? null} />
      <ConfirmDialog
        open={asked() !== null}
        title={asked()?.on ? "Turn night mode on?" : "Turn night mode off?"}
        text={
          asked()?.on
            ? "The status light of the Decos then goes off during the saved night hours. The hours stay as they are."
            : "The status light of the Decos then stays on at night. The saved night hours stay as they are."
        }
        confirm={asked()?.on ? "Turn on" : "Turn off"}
        onClose={() => setAsked(null)}
        onConfirm={() => {
          const it = asked()
          if (it) void run(() => setNightMode(it.on, it.seen))
        }}
      />
    </section>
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

function Values(props: { label: string; text: string; ref?: (it: HTMLPreElement) => void }) {
  return (
    <div class="min-w-0">
      <p class="mb-1 text-xs text-muted-foreground">{props.label}</p>
      <ScrollRegion label={props.label} class="max-h-80 overflow-auto rounded-md border border-border">
        <pre ref={(it) => props.ref?.(it)} class="p-3 font-mono text-xs/4">
          {props.text}
        </pre>
      </ScrollRegion>
    </div>
  )
}

/** The Deco's last answer to 0x401A, word for word. */
function Answer(props: { text: string | null }) {
  let shown!: HTMLPreElement
  const { result, copy } = createCopy(
    () => props.text ?? "",
    () => shown,
  )
  return (
    <Show when={props.text !== null} fallback={<EmptyLine text="Not read yet" />}>
      <Values
        label="The Deco's answer about its light"
        text={props.text ?? ""}
        ref={(it) => {
          shown = it
        }}
      />
      <div class="flex items-center gap-3">
        <Button variant="outline" onClick={() => void copy()}>
          Copy answer
        </Button>
        <span role="status" class={result() === "failed" ? "text-destructive" : "text-muted-foreground"}>
          {result() === "copied" ? "Copied" : result() === "failed" ? "Could not copy" : ""}
        </span>
      </div>
    </Show>
  )
}
