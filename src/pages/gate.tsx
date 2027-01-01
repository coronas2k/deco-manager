import type { JSX } from "@solidjs/web"
import { createEffect, createMemo, createSignal, flush, For, Match, Show, Switch } from "solid-js"
import { AddressBox } from "~/components/address-box"
import { Copyable } from "~/components/copy-button"
import { Countdown } from "~/components/countdown"
import { ForgetLogin } from "~/components/forget-login"
import { IconEye, IconEyeOff } from "~/components/icons"
import { Note } from "~/components/note"
import { NOT_REPORTED, Question } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { Field, FieldError, FieldLabel } from "~/components/ui/field"
import { Input } from "~/components/ui/input"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "~/components/ui/input-group"
import { type ConnectionState, isSavedLogin, UNREACHABLE_ADVICE } from "~/lib/connection"
import { CANNOT_SAVE, LOGIN_TEXT } from "~/lib/login-text"
import { useDeco } from "~/state"

/** The buttons here are a little higher than elsewhere. */
const ACTIONS = "actions [&>button]:min-h-9.5 phone:[&>button]:min-h-12 pointer-coarse:[&>button]:min-h-12"

const focusOn = (id: string) => {
  flush()
  document.getElementById(id)?.focus()
}

/** The pages without a menu: sign-in, and every state that has nothing to show or needs an answer. */
export function Gate() {
  const deco = useDeco()
  const state = () => deco.view().state
  /** The user wants the form instead of the page of this state. It lasts until the next answer. */
  const [form, setForm] = createSignal(false)
  createEffect(state, (now) => {
    if (now !== "connecting") setForm(false)
  })
  const showForm = () => {
    setForm(true)
    focusOn("address")
  }
  return (
    <div class="gate">
      <Switch fallback={<SignIn />}>
        <Match when={state() === "paused"}>
          <Page title="Paused">
            <p>The TP-Link Deco app can sign in now.</p>
            <div class={ACTIONS}>
              <Button onClick={deco.resume}>Resume</Button>
              <Button variant="outline" onClick={deco.disconnect}>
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
              <Button variant="outline" onClick={deco.pause}>
                Pause
              </Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "unreachable" && !form()}>
          <Page title="Can't reach your Deco">
            <p>{UNREACHABLE_ADVICE}</p>
            <Account host={deco.snapshot().host}>
              <Button variant="text" onClick={showForm}>
                Change
              </Button>
            </Account>
            <div class={ACTIONS}>
              <Button onClick={deco.resume}>Try again</Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "server_gone"}>
          <Page title="Server not reachable">
            <p>This page tries again by itself. Nothing was read from your Deco yet.</p>
          </Page>
        </Match>
        <Match when={state() === "unsupported" && !form()}>
          <Page title="This Deco is not supported">
            <p>It accepts only a TLS connection, which this app cannot use yet.</p>
            <Account host={deco.snapshot().host} />
            <div class={ACTIONS}>
              <Button
                onClick={() => {
                  deco.setAddress("")
                  showForm()
                }}
              >
                Try another address
              </Button>
            </div>
          </Page>
        </Match>
        <Match when={state() === "host_key_changed"}>
          <Identity />
        </Match>
      </Switch>
    </div>
  )
}

function Page(props: { title: string; note?: JSX.Element; children: JSX.Element }) {
  return (
    <div>
      <Head title={props.title}>{props.note}</Head>
      {props.children}
      <Foot />
    </div>
  )
}

/** The title, and under it what went wrong. The container is always there, so that a new note is read out. */
function Head(props: { title: string; children?: JSX.Element }) {
  const deco = useDeco()
  return (
    <div>
      <h1 tabindex="-1">{props.title}</h1>
      <div role="alert">
        {props.children}
        <Show when={deco.problem()}>
          <Note title="The app could not do that" text={deco.problem()} />
        </Show>
      </div>
    </div>
  )
}

/** "Log" is a short word: on touch it takes presses on 11px more at both sides. */
const LINK = "pointer-coarse:relative pointer-coarse:after:absolute pointer-coarse:after:inset-y-0 pointer-coarse:after:-inset-x-2.75"

function Foot() {
  const deco = useDeco()
  return (
    <p class="foot">
      <Button type="button" variant="quiet" class={LINK} data-opener="log" onClick={() => deco.showLog("log")}>
        Log
      </Button>
      <Button type="button" variant="quiet" class={LINK} data-opener="about" onClick={() => deco.openSub({ kind: "about" }, "about")}>
        About Deco
      </Button>
    </p>
  )
}

function Account(props: { host: string; children?: JSX.Element }) {
  const deco = useDeco()
  return (
    <div class="account">
      <p>
        <Show when={deco.email()}>
          <b class="block">{deco.email()}</b>
        </Show>
        <span class="muted">Deco at {props.host || deco.address()}</span>
      </p>
      {props.children}
    </div>
  )
}

function Identity() {
  const deco = useDeco()
  const connection = () => deco.snapshot().connection
  /** The fingerprint that the user was asked about, whatever arrives while the question is open. */
  const [asked, setAsked] = createSignal("")
  const asking = () => deco.question() === "trust"
  const keys = () =>
    [
      ["Known fingerprint", connection().old_fingerprint],
      ["New fingerprint", connection().new_fingerprint],
    ] as const
  return (
    <Page
      title="Check this Deco's identity"
      note={<Note lock title="No password was sent" text="The Deco at this address showed another identity than before." />}
    >
      <p>This happens after a factory reset or a replacement. It can also mean that another device is answering at this address.</p>
      <dl class="keys">
        <For each={keys()} keyed={false}>
          {(it) => (
            <div>
              <dt>{it()[0]}</dt>
              <dd>
                <Show when={it()[1]} fallback={NOT_REPORTED}>
                  <Copyable text={it()[1]} label={it()[0].toLowerCase()} class="fingerprint mr-auto" />
                </Show>
              </dd>
            </div>
          )}
        </For>
      </dl>
      <Show when={asking()}>
        <Question
          title="Trust this Deco from now on?"
          text="Only do this if you reset or replaced the Deco. Otherwise another device may be answering at this address."
          action="Trust this Deco"
          cancel="Cancel"
          onAction={() => {
            deco.cancelQuestion()
            void deco.trust(asked())
          }}
        />
      </Show>
      {/* Hidden and not removed, so that Cancel can give the focus back. */}
      <div class={[ACTIONS, { "hidden!": asking() }]}>
        <Button variant="outline" data-focus-first onClick={deco.disconnect}>
          Stay disconnected
        </Button>
        <Button
          variant="outline"
          data-opener="trust"
          disabled={!connection().new_fingerprint}
          onClick={() => {
            setAsked(connection().new_fingerprint)
            deco.ask("trust")
          }}
        >
          Trust this Deco
        </Button>
        <LastReading />
      </div>
    </Page>
  )
}

/** Sends nothing, and the state stays as it is. */
function LastReading() {
  const deco = useDeco()
  return (
    <Show when={deco.view().hasData}>
      <Button type="button" variant="outline" onClick={() => deco.showReading(true)}>
        See the last reading
      </Button>
    </Show>
  )
}

const NO_ERRORS = { address: "", email: "", password: "" }

function SignIn() {
  const deco = useDeco()
  /** While it connects, the page stays what it was. */
  const state = createMemo<ConnectionState>((before) => {
    const now = deco.view().state
    return now === "connecting" && before !== undefined ? before : now
  })
  const locked = () => state() === "locked"
  const [sending, setSending] = createSignal(false)
  const busy = () => sending() || deco.view().state === "connecting"
  // The only place that holds the password, from typing it until Connect.
  const [password, setPassword] = createSignal("")
  const [errors, setErrors] = createSignal(NO_ERRORS)
  /** While it is locked, the password is the one thing left to do. "Change" shows the other fields too. */
  const [edit, setEdit] = createSignal(false)
  const short = () => locked() && !edit() && deco.address().trim() !== "" && deco.email().trim() !== ""

  /** After a refused or uncertain sign-in, only a typed password may be sent. */
  const blankIsSaved = () => !locked() && isSavedLogin(deco.login(), deco.address(), deco.email())
  const change = (field: keyof typeof NO_ERRORS, set: (value: string) => void) => (value: string) => {
    // Without a saved login both fields are there from the start. They stay while somebody types in them.
    if (locked() && field !== "password") setEdit(true)
    set(value)
    setErrors((all) => ({ ...all, [field]: "" }))
  }
  const submit = async () => {
    if (busy()) return
    const typed = password()
    const missing = {
      address: deco.address().trim() ? "" : "Enter the Deco address.",
      email: deco.email().trim() ? "" : "Enter the account email.",
      password: typed || blankIsSaved() ? "" : "Enter the account password.",
    }
    setErrors(missing)
    const first = (["address", "email", "password"] as const).find((field) => missing[field])
    if (first) return focusOn(first)
    setPassword("")
    setSending(true)
    flush()
    await deco.connect(typed || null)
    setSending(false)
  }
  const help = () => {
    if (locked()) return "Nothing is sent until you press Connect."
    if (blankIsSaved()) return LOGIN_TEXT.saved
    if (deco.snapshot().connection.login_not_saved) return CANNOT_SAVE
    return LOGIN_TEXT.typed
  }
  return (
    <form
      novalidate
      onSubmit={(event) => {
        event.preventDefault()
        void submit()
      }}
    >
      <Head title={locked() ? "Enter the password again" : "Connect to your Deco"}>
        <Show when={deco.view().state === "locked"}>
          <Note
            lock
            title="Sign-in stopped"
            text={`${deco.snapshot().error} Nothing will be tried again until you enter the password, because repeated attempts can lock the account.`.trim()}
          />
        </Show>
        <Show when={deco.view().state === "failed"}>
          <Note title="Connection failed" text={deco.snapshot().error} />
        </Show>
      </Head>
      <Show
        when={!short()}
        fallback={
          <Account host={deco.address()}>
            <Button
              type="button"
              variant="text"
              aria-disabled={busy() ? "true" : undefined}
              onClick={() => {
                if (busy()) return
                setEdit(true)
                focusOn("address")
              }}
            >
              Change
            </Button>
          </Account>
        }
      >
        <AddressBox
          value={deco.address()}
          onInput={change("address", deco.setAddress)}
          error={errors().address}
          readOnly={busy()}
        />
        <Field data-field>
          <FieldLabel for="email">Account email</FieldLabel>
          <Input
            id="email"
            type="email"
            autocomplete="username"
            spellcheck="false"
            readonly={busy()}
            value={deco.email()}
            onValueChange={change("email", deco.setEmail)}
            aria-invalid={errors().email ? "true" : undefined}
            aria-describedby={errors().email ? "email-error" : undefined}
          />
          <FieldError id="email-error">{errors().email}</FieldError>
        </Field>
      </Show>
      <PasswordField
        value={password()}
        onInput={change("password", setPassword)}
        error={errors().password}
        readOnly={busy()}
        focusFirst={locked()}
      />
      <p class="muted -mt-2">{help()}</p>
      <div class={ACTIONS}>
        <Button type="submit" class="min-w-28" aria-disabled={busy() ? "true" : undefined}>
          {busy() ? "Connecting…" : "Connect"}
        </Button>
        <Show when={locked()} fallback={<ForgetLogin />}>
          <LastReading />
        </Show>
      </div>
      <Foot />
    </form>
  )
}

function PasswordField(props: {
  value: string
  onInput: (value: string) => void
  error: string
  readOnly: boolean
  focusFirst: boolean
}) {
  const [visible, setVisible] = createSignal(false)
  // After Connect the field is empty, and the next password starts hidden again.
  createEffect(
    () => props.value === "",
    (empty) => {
      if (empty) setVisible(false)
    },
  )
  return (
    <Field data-field>
      <FieldLabel for="password">Account password</FieldLabel>
      <InputGroup>
        <InputGroupInput
          id="password"
          type={visible() ? "text" : "password"}
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          readonly={props.readOnly}
          data-focus-first={props.focusFirst ? "" : undefined}
          value={props.value}
          onValueChange={props.onInput}
          aria-invalid={props.error ? "true" : undefined}
          aria-describedby={props.error ? "password-error" : undefined}
        />
        <InputGroupAddon align="inline-end">
          <InputGroupButton size="icon-sm" aria-label={visible() ? "Hide password" : "Show password"} onClick={() => setVisible(!visible())}>
            <Show when={visible()} fallback={<IconEye />}>
              <IconEyeOff />
            </Show>
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <FieldError id="password-error">{props.error}</FieldError>
    </Field>
  )
}
