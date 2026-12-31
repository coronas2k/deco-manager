import { createSignal, flush, Match, onSettled, Show, Switch } from "solid-js"
import { AddressBox } from "~/components/address-box"
import { CallLog } from "~/components/call-log"
import { ConfirmDialog } from "~/components/confirm-dialog"
import { CopyButton } from "~/components/copy-button"
import { Countdown } from "~/components/countdown"
import { EmailField, PasswordField } from "~/components/fields"
import { Row, SectionHeading, Sections, ValueRow } from "~/components/parts"
import { Segments } from "~/components/segments"
import { Button } from "~/components/ui/button"
import { isSavedLogin } from "~/lib/connection"
import { onWeb } from "~/lib/platform"
import { type AutoRefresh, useDeco } from "~/state"

/** What happens to the login of the Deco. On the web, everybody shares what the server knows. */
const TEXT = onWeb
  ? {
      saved: "The server still knows this login. Leave the password blank to use it.",
      typed: "Used only to sign in to the Deco. The server keeps it in memory and never saves it.",
      forget:
        "The server forgets the address, email and password, for everybody who uses it. You will need the password to connect again.",
    }
  : {
      saved: "Saved on this device. Leave the password blank to use it.",
      typed: "Used only to sign in. Stored in this device's secure storage.",
      forget:
        "The address, email and password are removed from this device. You will need the password to connect again.",
    }
const CANNOT_SAVE = "This device cannot save the password. You will need it again next time."

export function Connection() {
  const deco = useDeco()
  const state = () => deco.view().state
  const hasSession = () => ["connected", "refreshing", "stale", "paused", "waiting"].includes(state())
  return (
    <Sections>
      <Switch fallback={<SignIn />}>
        <Match when={state() === "server_gone"}>
          <ServerGone />
        </Match>
        <Match when={state() === "host_key_changed"}>
          <Identity />
        </Match>
        <Match when={hasSession()}>
          <Session />
        </Match>
      </Switch>
      <Refresh />
      <Show when={onWeb && state() !== "server_gone"}>
        <ThisServer />
      </Show>
      <CallLog />
    </Sections>
  )
}

function Heading(props: { text: string }) {
  return (
    <h2 class="text-xl/7 font-semibold">
      <bdi class="block text-left wrap-anywhere">{props.text}</bdi>
    </h2>
  )
}

const NO_ERRORS = { address: "", email: "", password: "" }

function SignIn() {
  const deco = useDeco()
  const state = () => deco.view().state
  const busy = () => state() === "connecting"
  const locked = () => state() === "locked"
  // The only place that holds the password, from typing it until Connect.
  const [password, setPassword] = createSignal("")
  const [errors, setErrors] = createSignal(NO_ERRORS)
  const inputs: Partial<Record<keyof typeof NO_ERRORS, HTMLInputElement>> = {}
  onSettled(() => deco.discovery.forget())

  /** After a rejected password, only a new one may be sent. */
  const blankIsSaved = () => !locked() && isSavedLogin(deco.login(), deco.address(), deco.email())
  const change = (field: keyof typeof NO_ERRORS, set: (value: string) => void) => (value: string) => {
    set(value)
    setErrors((all) => ({ ...all, [field]: "" }))
  }
  const submit = () => {
    if (busy()) return
    const typed = password()
    const missing = {
      address: deco.address().trim() ? "" : "Enter the Deco address.",
      email: deco.email().trim() ? "" : "Enter the account email.",
      password: typed || blankIsSaved() ? "" : "Enter the account password.",
    }
    setErrors(missing)
    const first = (["address", "email", "password"] as const).find((field) => missing[field])
    if (first) {
      flush()
      return inputs[first]?.focus()
    }
    setPassword("")
    void deco.connect(typed || null)
  }
  const help = () => {
    if (blankIsSaved()) return TEXT.saved
    if (deco.snapshot().connection.login_not_saved) return CANNOT_SAVE
    return TEXT.typed
  }
  return (
    <section class="grid max-w-104 gap-4">
      <div class="grid gap-2">
        <Heading text="Connect to your Deco" />
        <Switch>
          <Match when={locked()}>
            <p>Enter the password again. Nothing is sent until you press Connect.</p>
          </Match>
          <Match when={state() === "unreachable"}>
            <p class="wrap-anywhere">Can't reach your Deco at {deco.snapshot().host || deco.address()}.</p>
          </Match>
          <Match when={state() === "unsupported"}>
            <p>This Deco accepts only a TLS connection, which this app cannot use yet.</p>
            <Button
              variant="outline"
              class="justify-self-start"
              onClick={() => {
                deco.setAddress("")
                inputs.address?.focus()
              }}
            >
              Try another address
            </Button>
          </Match>
        </Switch>
      </div>
      <form
        novalidate
        class="grid gap-4"
        onSubmit={(event) => {
          event.preventDefault()
          submit()
        }}
      >
        <AddressBox
          ref={(it) => (inputs.address = it)}
          label="Deco address"
          value={deco.address()}
          onInput={change("address", deco.setAddress)}
          error={errors().address}
          readOnly={busy()}
        />
        <EmailField
          ref={(it) => (inputs.email = it)}
          label="Account email"
          autocomplete={onWeb ? "email" : undefined}
          value={deco.email()}
          onInput={change("email", deco.setEmail)}
          error={errors().email}
          readOnly={busy()}
        />
        <PasswordField
          ref={(it) => (inputs.password = it)}
          label="Account password"
          value={password()}
          onInput={change("password", setPassword)}
          error={errors().password}
          readOnly={busy()}
          focusFirst={locked()}
          // The password that a browser remembers for this page opens the server, not the Deco.
          autocomplete={onWeb ? "new-password" : undefined}
        />
        <p class="text-[0.8125rem]/[1.125rem] text-muted-foreground">{help()}</p>
        <div class="flex flex-wrap gap-2">
          <Button type="submit" disabled={busy()} focusableWhenDisabled class="min-w-28 pointer-coarse:min-w-28">
            {busy() ? "Connecting…" : state() === "unreachable" ? "Try again" : "Connect"}
          </Button>
          <ForgetLogin />
        </div>
      </form>
    </section>
  )
}

function ForgetLogin() {
  const deco = useDeco()
  const [asking, setAsking] = createSignal(false)
  return (
    <Show when={deco.login()?.host}>
      <Button variant="outline" onClick={() => setAsking(true)}>
        Forget saved login
      </Button>
      <ConfirmDialog
        open={asking()}
        title="Forget the saved login?"
        text={TEXT.forget}
        confirm="Forget login"
        onClose={() => setAsking(false)}
        onConfirm={() => void deco.forgetLogin()}
      />
    </Show>
  )
}

function Session() {
  const deco = useDeco()
  const state = () => deco.view().state
  return (
    <section class="grid gap-3">
      <Switch fallback={<Heading text={`Connected to ${deco.snapshot().host}`} />}>
        <Match when={state() === "paused"}>
          <Heading text="Paused" />
          <p>The TP-Link Deco app can sign in now.</p>
          <div class="flex flex-wrap gap-2">
            <Button onClick={() => void deco.resume()}>Resume</Button>
            <Button variant="outline" onClick={() => void deco.disconnect()}>
              Disconnect
            </Button>
          </div>
        </Match>
        <Match when={state() === "waiting"}>
          <Heading text="Waiting" />
          <p>
            The TP-Link Deco app is using the Deco. <Countdown />
          </p>
          <div>
            <Button variant="outline" onClick={() => void deco.pause()}>
              Pause
            </Button>
          </div>
        </Match>
      </Switch>
      <dl>
        <ValueRow label="Deco address" value={deco.snapshot().host} copy={deco.snapshot().host} />
        <ValueRow
          label="Account"
          caption={deco.snapshot().connection.login_not_saved ? CANNOT_SAVE : undefined}
          value={deco.login()?.email || "Not saved"}
        />
        <ValueRow label="Last update" value={deco.view().time} />
      </dl>
      <div class="flex flex-wrap gap-2">
        {/* On a computer this button is in the page bar. */}
        <Show when={deco.phone() && state() !== "paused" && state() !== "waiting"}>
          <Button
            variant="outline"
            aria-label="Pause and let the TP-Link Deco app connect"
            onClick={() => void deco.pause()}
          >
            Pause
          </Button>
        </Show>
        <Show when={state() !== "paused"}>
          <Button variant="outline" onClick={() => void deco.disconnect()}>
            Disconnect
          </Button>
        </Show>
        <ForgetLogin />
      </div>
      <Show when={onWeb}>
        <p class="text-[0.8125rem]/[1.125rem] text-muted-foreground">
          Everybody who uses this server shares this connection. These buttons work for all of them.
        </p>
      </Show>
    </section>
  )
}

function ServerGone() {
  return (
    <section class="grid gap-2">
      <Heading text="Server not reachable" />
      <p>
        The server that shows this page does not answer. Check that it runs, and that this device is in your home
        network.
      </p>
    </section>
  )
}

/** The sign-in to the server is not the connection to the Deco. */
function ThisServer() {
  const deco = useDeco()
  return (
    <section class="grid justify-items-start gap-2">
      <SectionHeading title="This server" />
      <p>You are signed in to the server that shows this page. Signing out does not disconnect the Deco.</p>
      <Button variant="outline" onClick={() => void deco.signOut()}>
        Sign out of this server
      </Button>
    </section>
  )
}

function Identity() {
  const deco = useDeco()
  const connection = () => deco.snapshot().connection
  /** The fingerprint that the user was asked about, whatever arrives while the question is open. */
  const [asked, setAsked] = createSignal("")
  return (
    <section class="grid gap-3">
      <Heading text="Check this Deco's identity" />
      <dl>
        <Fingerprint label="Known fingerprint" value={connection().old_fingerprint} />
        <Fingerprint label="New fingerprint" value={connection().new_fingerprint} />
      </dl>
      <p>
        This happens after a factory reset or a replacement. It can also mean that another device is answering at this
        address. No password was sent.
      </p>
      <div class="flex flex-wrap gap-2">
        <Button variant="outline" data-focus-first onClick={() => void deco.disconnect()}>
          Stay disconnected
        </Button>
        <Button
          variant="outline"
          disabled={!connection().new_fingerprint}
          onClick={() => setAsked(connection().new_fingerprint)}
        >
          Trust this Deco
        </Button>
      </div>
      <ConfirmDialog
        open={asked() !== ""}
        title="Trust this Deco from now on?"
        text="Only do this if you reset or replaced the Deco. Otherwise another device may be answering at this address."
        confirm="Trust this Deco"
        onClose={() => setAsked("")}
        onConfirm={() => void deco.trust(asked())}
      />
    </section>
  )
}

function Fingerprint(props: { label: string; value: string }) {
  let value!: HTMLElement
  return (
    <Row label={props.label}>
      <span ref={value} class="min-w-0 font-mono text-xs/5 wrap-anywhere">
        {props.value || "Not reported"}
      </span>
      <Show when={props.value}>
        {(text) => <CopyButton text={text()} label={props.label} source={() => value} />}
      </Show>
    </Row>
  )
}

const REFRESH_CHOICES: { value: AutoRefresh; label: string }[] = [
  { value: "on", label: "On (30 s)" },
  { value: "off", label: "Off" },
]

function Refresh() {
  const deco = useDeco()
  return (
    <section>
      <SectionHeading title="Refresh" />
      <div class="flex min-h-11 flex-wrap items-center justify-between gap-x-6 gap-y-2 py-2">
        <div>
          <p class="font-medium">Auto-refresh</p>
          <p class="text-xs text-muted-foreground">Runs only while Deco is on screen.</p>
        </div>
        <Segments
          label="Auto-refresh"
          name="auto-refresh"
          choices={REFRESH_CHOICES}
          value={deco.autoRefresh()}
          onChange={deco.setAutoRefresh}
        />
      </div>
    </section>
  )
}
