import type { JSX } from "@solidjs/web"
import { createEffect, createSignal, createUniqueId, For, Match, onSettled, Show, Switch } from "solid-js"
import { IconEye, IconEyeOff } from "~/components/icons"
import { CopyButton, Question } from "~/components/parts"
import { ADVICE, Countdown, Note } from "~/components/strip"
import { Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteItem, AutocompleteList, AutocompleteStatus } from "~/components/ui/autocomplete"
import { Button } from "~/components/ui/button"
import { Field, FieldError, FieldLabel } from "~/components/ui/field"
import { Input } from "~/components/ui/input"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "~/components/ui/input-group"
import { KEYS, NO_ANSWER } from "~/data"
import { useFlow } from "~/state"

/** The buttons here are a little higher than elsewhere. */
const ACTIONS = "actions [&>button]:min-h-9.5 phone:[&>button]:min-h-12 pointer-coarse:[&>button]:min-h-12"

/** The pages without a menu: sign-in, and every state in which there is nothing to show yet. */
export function Gate() {
  const flow = useFlow()
  const state = () => flow.ui.state
  return (
    <main class="gate">
      <Switch fallback={<SignIn />}>
        <Match when={state() === "paused"}>
          <Page title="Paused">
            <p>The TP-Link Deco app can sign in now.</p>
            <div class={ACTIONS}>
              <Button onClick={flow.signInAgain}>Resume</Button>
              <Button variant="outline" onClick={flow.leave}>
                Disconnect
              </Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "waiting"}>
          <Page title="The TP-Link Deco app is using the Deco">
            <p>
              <Countdown />
            </p>
            <p class="muted">Only one app can be signed in at a time. Close the other app, or pause Deco to keep using it.</p>
            <div class={ACTIONS}>
              <Button variant="outline" onClick={flow.pause}>
                Pause
              </Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "unreachable"}>
          <Page title="Can't reach your Deco">
            <p>{ADVICE}</p>
            <Account>
              <Button variant="text" onClick={flow.elsewhere}>
                Change
              </Button>
            </Account>
            <div class={ACTIONS}>
              <Button onClick={flow.retry}>Try again</Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "server"}>
          <Page title="Server not reachable">
            <p>This page tries again by itself. Nothing was read from your Deco yet.</p>
          </Page>
        </Match>
        <Match when={state() === "unsupported"}>
          <Page title="This Deco is not supported">
            <p>It accepts only a TLS connection, which this app cannot use yet.</p>
            <Account />
            <div class={ACTIONS}>
              <Button onClick={flow.elsewhere}>Try another address</Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "identity"}>
          <Identity />
        </Match>
      </Switch>
    </main>
  )
}

function Page(props: { title: string; children: JSX.Element }) {
  return (
    <div>
      <h1>{props.title}</h1>
      {props.children}
      <Foot />
    </div>
  )
}

/** "Log" is a short word: on touch it takes presses on 11px more at both sides. */
const LINK = "pointer-coarse:relative pointer-coarse:after:absolute pointer-coarse:after:inset-y-0 pointer-coarse:after:-inset-x-2.75"

function Foot() {
  const flow = useFlow()
  return (
    <p class="foot">
      <Button variant="quiet" class={LINK} onClick={flow.showLog}>
        Log
      </Button>
      <Button variant="quiet" class={LINK} onClick={() => flow.show("about")}>
        About Deco
      </Button>
    </p>
  )
}

function Account(props: { children?: JSX.Element }) {
  const flow = useFlow()
  return (
    <div class="account">
      <p>
        <b class="block">{flow.ui.email}</b>
        <span class="muted">Deco at {flow.ui.address}</span>
      </p>
      {props.children}
    </div>
  )
}

function Identity() {
  const flow = useFlow()
  let safe!: HTMLButtonElement
  onSettled(() => {
    if (document.activeElement === document.body) safe.focus({ preventScroll: true })
  })
  return (
    <Page title="Check this Deco's identity">
      <Note lock title="No password was sent" text="The Deco at this address showed another identity than before." />
      <p>This happens after a factory reset or a replacement. It can also mean that another device is answering at this address.</p>
      <dl class="keys">
        <For each={KEYS}>
          {([label, value]) => (
            <div>
              <dt>{label}</dt>
              <dd>
                <code>{value}</code>
                <CopyButton text={value} label={label.toLowerCase()} />
              </dd>
            </div>
          )}
        </For>
      </dl>
      <Show when={flow.ui.question === "trust"}>
        <Question
          title="Trust this Deco from now on?"
          text="Only do this if you reset or replaced the Deco. Otherwise another device may be answering at this address."
          action="Trust this Deco"
          cancel="Cancel"
          onAction={flow.trust}
        />
      </Show>
      {/* Hidden and not removed, so that Cancel can give the focus back. */}
      <div class={[ACTIONS, { "!hidden": flow.ui.question === "trust" }]}>
        <Button variant="outline" ref={safe} onClick={flow.leave}>
          Stay disconnected
        </Button>
        <Button variant="outline" onClick={() => flow.askFor("trust")}>
          Trust this Deco
        </Button>
        <Button variant="outline" onClick={() => flow.showReading(true)}>
          See the last reading
        </Button>
      </div>
    </Page>
  )
}

function SignIn() {
  const flow = useFlow()
  const [visible, setVisible] = createSignal(false)
  const locked = () => flow.ui.state === "locked"
  const busy = () => flow.ui.state === "connecting"
  const short = () => locked() && !flow.ui.edit
  const set = (key: "email" | "password", value: string) =>
    flow.setUi((d) => {
      d[key] = value
      delete d.errors[key]
    })
  // While it is locked, the password is the one thing left to do.
  onSettled(() => {
    if (locked() && document.activeElement === document.body) document.getElementById("password")?.focus({ preventScroll: true })
  })
  const invalid = (key: "address" | "email" | "password") =>
    flow.ui.errors[key] ? ({ "aria-invalid": "true", "aria-describedby": `${key}-error` } as const) : {}
  return (
    <form
      novalidate
      onSubmit={(event) => {
        event.preventDefault()
        flow.submit()
      }}
    >
      <h1>{locked() ? "Enter the password again" : "Connect to your Deco"}</h1>
      <Show when={locked()}>
        <Note
          lock
          title="Sign-in stopped"
          text="The Deco refused the email or password. Nothing will be tried again until you enter the password, because repeated attempts can lock the account."
        />
      </Show>
      <Show when={flow.ui.state === "failed"}>
        <Note title="Connection failed" text={NO_ANSWER} />
      </Show>
      <Show
        when={!short()}
        fallback={
          <Account>
            <Button
              variant="text"
              onClick={() => {
                flow.edit()
                document.getElementById("address")?.focus()
              }}
            >
              Change
            </Button>
          </Account>
        }
      >
        <AddressField readOnly={busy()} invalid={invalid("address")} />
        <Field>
          <FieldLabel for="email">Account email</FieldLabel>
          <Input
            id="email"
            inputmode="email"
            autocomplete="off"
            readonly={busy()}
            value={flow.ui.email}
            onValueChange={(value) => set("email", value)}
            {...invalid("email")}
          />
          <FieldError id="email-error">{flow.ui.errors.email}</FieldError>
        </Field>
      </Show>
      <Field>
        <FieldLabel for="password">Account password</FieldLabel>
        <InputGroup>
          <InputGroupInput
            id="password"
            type={visible() ? "text" : "password"}
            autocomplete="off"
            readonly={busy()}
            value={flow.ui.password}
            onValueChange={(value) => set("password", value)}
            {...invalid("password")}
          />
          <InputGroupAddon align="inline-end">
            <InputGroupButton size="icon-sm" aria-label={visible() ? "Hide password" : "Show password"} onClick={() => setVisible(!visible())}>
              {visible() ? <IconEyeOff /> : <IconEye />}
            </InputGroupButton>
          </InputGroupAddon>
        </InputGroup>
        <FieldError id="password-error">{flow.ui.errors.password}</FieldError>
      </Field>
      <p class="muted -mt-2">
        {locked()
          ? "Nothing is sent until you press Connect."
          : flow.ui.saved
            ? "Saved on this device. Leave the password blank to use it."
            : "Used only to sign in. Stored in this device's secure storage."}
      </p>
      <div class={ACTIONS}>
        <Button type="submit" aria-disabled={busy() ? "true" : undefined}>
          {busy() ? "Connecting…" : "Connect"}
        </Button>
        <Show when={locked()}>
          <Button variant="outline" onClick={() => flow.showReading(true)}>
            See the last reading
          </Button>
        </Show>
      </div>
      <Foot />
    </form>
  )
}

/** Typed, or picked from the Decos that answer on this network. */
function AddressField(props: { readOnly: boolean; invalid: { "aria-invalid"?: "true"; "aria-describedby"?: string } }) {
  const flow = useFlow()
  const [open, setOpen] = createSignal(false)
  const [found, setFound] = createSignal<{ ip: string; model: string }[]>([])
  const label = createUniqueId()
  // The search takes a second here. The app starts it once, when the list opens.
  const searches = () => open() && !found().length
  createEffect(searches, (is) => {
    if (!is) return
    const timer = setTimeout(() => setFound(flow.home.units.slice(0, 1).map(({ ip, model }) => ({ ip, model }))), 1000)
    return () => clearTimeout(timer)
  })
  const fill = (value: string) =>
    flow.setUi((d) => {
      d.address = value
      delete d.errors.address
    })
  return (
    <Field>
      <FieldLabel for="address" id={label}>
        Deco address
      </FieldLabel>
      <Autocomplete
        value={flow.ui.address}
        onValueChange={fill}
        open={open() && !props.readOnly}
        // Typing does not open it: the text is an address, not a search.
        onOpenChange={(next, details) => setOpen(next && details.reason !== "input-change")}
        filter={false}
        readOnly={props.readOnly}
      >
        <AutocompleteInput id="address" placeholder="Select or type an address" autocomplete="off" showTrigger {...props.invalid} />
        <AutocompleteContent class="p-0">
          <AutocompleteStatus class="px-3.5 py-3 text-muted-foreground empty:hidden">{found().length ? "" : "Looking for Decos…"}</AutocompleteStatus>
          <AutocompleteList aria-labelledby={label} class={found().length ? undefined : "hidden"}>
            <For each={found()}>
              {(it) => (
                <AutocompleteItem value={it.ip} label={it.ip} class="justify-between">
                  <b class="font-medium">{it.ip}</b>
                  <span class="text-muted-foreground">{it.model}</span>
                </AutocompleteItem>
              )}
            </For>
          </AutocompleteList>
        </AutocompleteContent>
      </Autocomplete>
      <FieldError id="address-error">{flow.ui.errors.address}</FieldError>
    </Field>
  )
}
