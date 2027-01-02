import type { JSX } from "@solidjs/web"
import { createSignal, createUniqueId, For, onSettled, Show, untrack } from "solid-js"
import type { SettingChange } from "~/bindings/SettingChange"
import { IconChevronDown } from "~/components/icons"
import { Question } from "~/components/parts"
import { PillMenu } from "~/components/pill-menu"
import { ScrollRegion } from "~/components/scroll-region"
import { Button } from "~/components/ui/button"
import { DropdownMenuRadioGroup, DropdownMenuRadioItem } from "~/components/ui/dropdown-menu"
import { Field, FieldLabel } from "~/components/ui/field"
import { Input } from "~/components/ui/input"
import { Switch } from "~/components/ui/switch"
import { type Spot, spotLabel, spotOf } from "~/lib/changes"
import { type Deco, useDeco } from "~/state"

/** The last change, unless it ended well. */
export function openChange(settings: Deco["settings"]): SettingChange | null {
  const change = settings.change()
  return change && change.stage !== "done" ? change : null
}

/** How far the change of one spot is, and whether another one can go out. */
export function useChange(spot: () => Spot) {
  const { settings } = useDeco()
  const own = () => {
    const it = openChange(settings)
    return it && spotOf(it) === spot() ? it : null
  }
  /** Sent without a clear result. Until there is one, no other change goes out. */
  const waits = () => {
    const it = openChange(settings)
    return it && it.stage !== "refused" ? it : null
  }
  return {
    blocked: () => waits() !== null || settings.pressed() !== null,
    underway: () => (own()?.stage === "checking" ? "Checking…" : settings.pressed() === spot() ? "Sending…" : ""),
    /** The last change of this spot, when it worked. */
    confirmed: () => {
      const last = settings.change()
      return settings.done()?.spot === spot() && last?.stage === "done" && spotOf(last) === spot() ? last : null
    },
    problem: () => {
      const it = settings.problem()
      return it?.spot === spot() && settings.pressed() === null ? it.text : ""
    },
    result: () => (settings.pressed() === null ? own() : null),
    /** What holds this spot back: a change of another one. */
    other: () => {
      const it = waits()
      return it && !own() ? `Waits for the result of the last change: ${spotLabel(spotOf(it))}.` : ""
    },
    own,
  }
}

type Notes = { spot: Spot; reason?: string }

function useNotes(props: Notes) {
  const change = useChange(() => props.spot)
  const reason = () => (change.own() ? "" : (props.reason ?? ""))
  return { change, reason, any: () => Boolean(change.problem() || change.result() || reason()) }
}

/** What there is to say below a spot: why nothing was sent, how the change ended, and why there is no control. */
export function ChangeNotes(props: Notes & { label: string }) {
  const { settings } = useDeco()
  const { change, reason, any } = useNotes(props)
  return (
    // Always there, so that a screen reader hears what comes.
    <div role="status" class={any() ? "grid min-w-0 basis-full gap-3" : "sr-only"}>
      <Show when={change.problem()}>{(text) => <p class="bad-text">{text()}</p>}</Show>
      <Show when={change.result()}>
        {(it) => (
          <Result change={it()} label={props.label} onChecked={() => void settings.checked(props.spot, it().since_ms)} />
        )}
      </Show>
      <Show when={reason()}>{(text) => <p class="muted text-caption">{text()}</p>}</Show>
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

/** A switch that moves only when the Deco reports the new value. */
export function ChangeSwitch(props: { spot: Spot; label: string; opener?: string; on: boolean; onPress: () => void }) {
  const change = useChange(() => props.spot)
  return (
    <Switch
      aria-label={props.label}
      data-opener={props.opener}
      aria-busy={change.underway() ? "true" : undefined}
      // Not `disabled`: the switch keeps the focus while the change is on its way.
      aria-disabled={change.blocked() ? "true" : undefined}
      class={change.blocked() && !change.underway() ? "opacity-50" : undefined}
      checked={props.on}
      onCheckedChange={(_, details) => {
        details.cancel()
        if (!change.blocked()) props.onPress()
      }}
    >
      {props.on ? "On" : "Off"}
    </Switch>
  )
}

/** A row whose value can be changed. Below it stand the question or form that belongs to it, and how the change went. */
export function ChangeRow(props: {
  spot: Spot
  label: string
  /** The value, as text. Left out when `control` tells it. */
  value?: string
  caption?: string
  control?: JSX.Element
  /** Why there is no control, or why it waits. */
  reason?: string
  rowId?: string
  /** Whether that question or form is open. */
  open?: boolean
  /** Another row of the same spot has the notes. */
  quiet?: boolean
  children?: JSX.Element
}) {
  const notes = useNotes(props)
  return (
    <div class="row setting" data-row={props.rowId ?? props.spot}>
      <dt class="min-w-0 flex-1">
        {props.label}
        <small role="status">{props.caption}</small>
      </dt>
      <dd class={props.value === undefined ? "flex" : "value max-w-[55%]"}>
        <Show when={props.value !== undefined} fallback={props.control}>
          <bdi class="whitespace-pre-line">{props.value}</bdi>
        </Show>
      </dd>
      <Show when={props.open}>
        <dd class="contents">{props.children}</dd>
      </Show>
      <Show when={!props.quiet}>
        <dd class={notes.any() ? "contents" : "sr-only"}>
          <ChangeNotes spot={props.spot} label={props.label} reason={props.reason} />
        </dd>
      </Show>
    </div>
  )
}

/** A row with a switch. What stands below the label tells how far the change is. C-23. */
export function SwitchRow(props: {
  spot: Spot
  label: string
  /** What stands at the right without a switch, and below the label with one if it says more. */
  value: string
  /** Null when there is no switch: it was not read, cannot be changed, or the data is old. */
  on: boolean | null
  reason?: string
  /** Asked before a change to this value goes out. */
  warning?: (to: boolean) => string | undefined
  /** What the user types as well before a change to this value. The Rust side compares it. */
  word?: (to: boolean) => string | undefined
  rowId?: string
  onSend: (to: boolean, word: string) => Promise<boolean>
}) {
  const deco = useDeco()
  const change = useChange(() => props.spot)
  const id = () => `setting-${props.spot}`
  /** What the question is about. It stays the same when the Deco reports another value meanwhile. */
  const [wanted, setWanted] = createSignal<boolean | null>(null)
  const word = () => (props.on ? "On" : "Off")
  const confirmed = () => {
    const last = change.confirmed()
    // Only a switch of the whole network tells where it was put.
    return last && (last.setting === null || last.on === props.on) ? `${word()}, confirmed by the Deco` : ""
  }
  /** A value that says more than the switch, such as the hours of the night mode. */
  const more = () => (["On", "Off", "Not reported"].includes(props.value) ? "" : props.value)

  const send = (to: boolean) => {
    if (!change.blocked() && props.on !== null) void props.onSend(to, "")
  }
  const action = () => `Turn ${wanted() ? "on" : "off"} ${props.label}`
  const text = () => props.warning?.(wanted() === true) ?? ""
  const press = () => {
    if (!props.warning?.(!props.on)) return send(!props.on)
    setWanted(!props.on)
    deco.ask(id())
  }
  return (
    <ChangeRow
      spot={props.spot}
      rowId={props.rowId}
      label={props.label}
      value={props.on === null ? props.value : undefined}
      caption={props.on === null ? "" : change.underway() || confirmed() || more()}
      control={
        <ChangeSwitch spot={props.spot} label={props.label} opener={id()} on={props.on === true} onPress={press} />
      }
      reason={props.on !== null ? change.other() : props.reason}
      open={props.on !== null && wanted() !== null && deco.question() === id()}
    >
      <Show
        when={props.word?.(wanted() === true)}
        fallback={
          <Question
            text={text()}
            action={`Turn ${wanted() ? "on" : "off"} ${inSentence(props.label)}`}
            cancel={`Keep it ${wanted() ? "off" : "on"}`}
            onAction={() => {
              const to = wanted() === true
              deco.cancelQuestion()
              send(to)
            }}
          />
        }
      >
        {(word) => (
          <ChangeForm
            spot={props.spot}
            title={action()}
            fields={[wordField(word())]}
            action={wanted() ? "Turn on" : "Turn off"}
            text={text()}
            onSend={(values) => props.onSend(wanted() === true, values.word)}
          />
        )}
      </Show>
    </ChangeRow>
  )
}

/** Names such as "UPnP" and "Deco" keep their letters. */
const inSentence = (label: string) => label.replace(/^[A-Z](?=[a-z])/, (first) => first.toLowerCase())

const DONE = "Confirmed by the Deco"
/** The word that makes sure that nobody confirms from habit. */
export const wordField = (word: string): FormField => ({ name: "word", label: `Type ${word} to confirm`, value: "" })

/** A row with a value and a button that opens the form for it. C-29. */
export function FormRow(props: {
  spot: Spot
  label: string
  value: string
  /** Without it there is only the value, and `reason` can say why. */
  editable: boolean
  reason?: string
  /** The name of the button that opens the form, and the title of the form. */
  title: string
  fields: FormField[]
  text?: string
  rowId?: string
  onSend: (values: Record<string, string>) => Promise<boolean>
}) {
  const deco = useDeco()
  const change = useChange(() => props.spot)
  const id = () => `form-${props.spot}`
  return (
    <ChangeRow
      spot={props.spot}
      rowId={props.rowId}
      label={props.label}
      value={props.editable ? undefined : props.value}
      caption={props.editable ? change.underway() || (change.confirmed() ? DONE : "") : ""}
      control={
        <span class="flex flex-wrap items-center justify-end gap-x-3">
          <bdi class="muted wrap-anywhere">{props.value}</bdi>
          <Button
            variant="text"
            aria-label={props.title}
            data-opener={id()}
            aria-disabled={change.blocked() ? "true" : undefined}
            onClick={() => !change.blocked() && deco.ask(id())}
          >
            Change
          </Button>
        </span>
      }
      reason={props.editable ? change.other() : props.reason}
      open={props.editable && deco.question() === id()}
    >
      <ChangeForm
        spot={props.spot}
        title={props.title}
        fields={props.fields}
        action="Save"
        text={props.text}
        onSend={props.onSend}
      />
    </ChangeRow>
  )
}

/** A pill with the values that the Deco takes. Choosing one sends it. */
export function ChangePill(props: {
  spot: Spot
  title: string
  options: [value: string, label: string][]
  chosen: string
  opener?: string
  onPick: (value: string) => void
}) {
  const change = useChange(() => props.spot)
  const label = () => props.options.find(([value]) => value === props.chosen)?.[1] ?? props.chosen
  return (
    <Show when={!change.blocked()} fallback={<bdi class="muted">{label()}</bdi>}>
      <PillMenu
        title={props.title}
        label={`${props.title}: ${label()}`}
        opener={props.opener}
        align="end"
        pill={
          <>
            {label()}
            <IconChevronDown size={14} />
          </>
        }
      >
        <DropdownMenuRadioGroup
          value={props.chosen}
          onValueChange={(next) => String(next) !== props.chosen && props.onPick(String(next))}
        >
          <For each={props.options}>
            {([value, name]) => (
              <DropdownMenuRadioItem value={value} closeOnSelect>
                {name}
              </DropdownMenuRadioItem>
            )}
          </For>
        </DropdownMenuRadioGroup>
      </PillMenu>
    </Show>
  )
}

/** A row with such a pill. */
export function PickRow(props: {
  spot: Spot
  label: string
  value: string
  editable: boolean
  reason?: string
  options: [value: string, label: string][]
  chosen: string
  /** Asked before the choice goes out. */
  warning?: string
  rowId?: string
  /** Another row of the same spot tells how the change went. */
  quiet?: boolean
  onPick: (value: string) => void
}) {
  const deco = useDeco()
  const change = useChange(() => props.spot)
  const id = () => `pick-${props.rowId ?? props.spot}`
  const [wanted, setWanted] = createSignal("")
  const named = (value: string) => props.options.find(([it]) => it === value)?.[1] ?? value
  const pick = (value: string) => {
    if (!props.warning) return props.onPick(value)
    setWanted(value)
    deco.ask(id())
  }
  return (
    <ChangeRow
      spot={props.spot}
      rowId={props.rowId}
      label={props.label}
      quiet={props.quiet}
      value={props.editable ? undefined : props.value}
      caption={props.editable && !props.quiet ? change.underway() || (change.confirmed() ? DONE : "") : ""}
      control={
        <ChangePill
          spot={props.spot}
          title={props.label}
          options={props.options}
          chosen={props.chosen}
          opener={id()}
          onPick={pick}
        />
      }
      reason={props.editable ? change.other() : props.reason}
      open={props.editable && deco.question() === id()}
    >
      <Question
        text={props.warning ?? ""}
        action={`Change to ${named(wanted())}`}
        cancel={`Keep ${named(props.chosen)}`}
        onAction={() => {
          const value = wanted()
          deco.cancelQuestion()
          if (!change.blocked()) props.onPick(value)
        }}
      />
    </ChangeRow>
  )
}

export type FormField = { label: string; value: string; placeholder?: string; numeric?: boolean; name: string }

/**
 * A few values that go out together. It stands in place like a question (C-21), with the focus in its first field,
 * and stays open when the values were not taken. C-29.
 */
export function ChangeForm(props: {
  spot: Spot
  title: string
  fields: FormField[]
  action: string
  text?: string
  /** True when the change was taken. */
  onSend: (values: Record<string, string>) => Promise<boolean>
}) {
  const deco = useDeco()
  const change = useChange(() => props.spot)
  const id = createUniqueId()
  // As they were when it opened: a refresh must not touch what the user types.
  const fields = untrack(() => props.fields)
  let form!: HTMLFormElement
  onSettled(() => {
    form.querySelector("input")?.focus()
    form.scrollIntoView({ block: "nearest" })
  })
  const submit = async (event: SubmitEvent) => {
    event.preventDefault()
    if (change.blocked()) return
    const values = Object.fromEntries([...new FormData(form)].map(([name, value]) => [name, String(value)]))
    if ((await props.onSend(values)) && form.isConnected) deco.cancelQuestion()
  }
  return (
    <form ref={form} class="change-form" aria-label={props.title} onSubmit={(event) => void submit(event)} novalidate>
      <b class="font-semibold">{props.title}</b>
      <Show when={props.text}>
        <p class="muted">{props.text}</p>
      </Show>
      <For each={fields}>
        {(it) => (
          <Field>
            <FieldLabel for={`${id}-${it.name}`}>{it.label}</FieldLabel>
            <Input
              id={`${id}-${it.name}`}
              name={it.name}
              defaultValue={it.value}
              placeholder={it.placeholder}
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
              inputmode={it.numeric ? "decimal" : undefined}
            />
          </Field>
        )}
      </For>
      <div class="flex flex-wrap gap-2">
        <Button type="submit" aria-disabled={change.blocked() ? "true" : undefined}>
          {props.action}
        </Button>
        <Button type="button" variant="outline" onClick={deco.cancelQuestion}>
          Cancel
        </Button>
      </div>
    </form>
  )
}
