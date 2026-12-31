import type { JSX } from "@solidjs/web"
import { createSignal, flush, Match, onSettled, Switch } from "solid-js"
import { PasswordField } from "~/components/fields"
import { IconDeco } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { post, signIn, whenSignedOut } from "~/lib/server"

const ASK_AGAIN_MS = 3000

/**
 * Only on the web: shows the app to a browser that is signed in to the server. This is
 * about who may use the server. The login of the Deco is on the Connection screen.
 */
export function ServerAccess(props: { children: JSX.Element }) {
  const [state, setState] = createSignal<"asking" | "gone" | "signed-out" | "signed-in">("asking")
  onSettled(() => {
    let timer: ReturnType<typeof setTimeout> | undefined
    let over = false
    whenSignedOut(() => {
      over = true
      setState("signed-out")
    })
    const ask = () =>
      post("current_snapshot").then(
        () => setState("signed-in"),
        () => {
          if (over) return
          setState("gone")
          timer = setTimeout(ask, ASK_AGAIN_MS)
        },
      )
    void ask()
    return () => {
      over = true
      clearTimeout(timer)
    }
  })
  return (
    <Switch>
      <Match when={state() === "signed-in"}>{props.children}</Match>
      <Match when={state() === "signed-out"}>
        <SignInToServer onDone={() => setState("signed-in")} />
      </Match>
      <Match when={state() === "gone"}>
        <Page title="Server not reachable">
          <p role="status">The server that shows this page does not answer. This page tries again by itself.</p>
        </Page>
      </Match>
    </Switch>
  )
}

function Page(props: { title: string; children: JSX.Element }) {
  return (
    <main class="page-x scroll-area flex h-(--app-height,100dvh) flex-col pt-[max(--spacing(8),env(safe-area-inset-top))] pb-[max(--spacing(8),env(safe-area-inset-bottom))]">
      <div class="m-auto grid w-full max-w-90 gap-4">
        <div class="flex items-center gap-3">
          <span class="flex size-5 items-center justify-center rounded-sm bg-brand text-brand-foreground">
            <IconDeco size={14} />
          </span>
          <span class="text-[0.9375rem]/5 font-semibold">Deco</span>
        </div>
        <h1 class="text-xl/7 font-semibold">{props.title}</h1>
        {props.children}
      </div>
    </main>
  )
}

function SignInToServer(props: { onDone: () => void }) {
  const [password, setPassword] = createSignal("")
  const [error, setError] = createSignal("")
  const [busy, setBusy] = createSignal(false)
  let input: HTMLInputElement | undefined
  onSettled(() => input?.focus())

  const submit = async () => {
    if (busy()) return
    const typed = password()
    if (!typed) {
      setError("Enter the access password.")
      return input?.focus()
    }
    setBusy(true)
    setError("")
    try {
      await signIn(typed)
      props.onDone()
    } catch (reason) {
      setPassword("")
      setBusy(false)
      setError(typeof reason === "string" ? reason : "Try again.")
      flush()
      input?.focus()
    }
  }
  return (
    <Page title="Sign in to this server">
      <form
        novalidate
        class="grid gap-4"
        onSubmit={(event) => {
          event.preventDefault()
          void submit()
        }}
      >
        <PasswordField
          ref={(it) => (input = it)}
          label="Access password"
          value={password()}
          onInput={(value) => {
            setPassword(value)
            setError("")
          }}
          error={error()}
          readOnly={busy()}
          focusFirst={false}
          autocomplete="current-password"
        />
        <p class="text-[0.8125rem]/[1.125rem] text-muted-foreground">
          The password that was chosen for this server. It is not your TP-Link password.
        </p>
        <div>
          <Button type="submit" disabled={busy()} focusableWhenDisabled class="min-w-28 pointer-coarse:min-w-28">
            {busy() ? "Signing in…" : "Sign in"}
          </Button>
        </div>
      </form>
    </Page>
  )
}
