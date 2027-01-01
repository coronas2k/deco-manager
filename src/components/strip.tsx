import type { JSX } from "@solidjs/web"
import { Match, Show, Switch } from "solid-js"
import { Countdown } from "~/components/countdown"
import { IconInfo, IconLock, IconWarning } from "~/components/icons"
import { Alert, AlertAction, AlertDescription, AlertTitle } from "~/components/ui/alert"
import { Button } from "~/components/ui/button"
import { ago, UNREACHABLE_ADVICE } from "~/lib/connection"
import { type Deco, useDeco } from "~/state"

/** "Try again" in the strip and in the panel. Each press is one request. */
export const tryAgain = (deco: Deco) => (deco.view().state === "failed" ? deco.refresh() : void deco.resume())

/**
 * At most two lines: one about the connection, then one about a refused step or a partial
 * read. Both containers are always there, so that a new line is read out. C-14.
 */
export function Strip() {
  const deco = useDeco()
  const state = () => deco.view().state
  const since = () => (deco.view().time ? `Showing data from ${deco.view().time}.` : "")
  const answer = () => deco.showReading(false)
  const danger = () => ["failed", "locked", "host_key_changed"].includes(state())
  return (
    <div class="flex flex-none flex-col">
      {/* A refused step comes second, also when the line about the connection is no danger. */}
      <div role="alert" class={danger() ? undefined : "order-last"}>
        <Switch>
          <Match when={state() === "failed"}>
            <Line
              tone="danger"
              title="Connection failed"
              text={join(deco.snapshot().error, since())}
              action={["Try again", () => tryAgain(deco)]}
            />
          </Match>
          <Match when={state() === "locked"}>
            <Line
              tone="danger"
              lock
              title="Sign-in stopped"
              text={join(deco.snapshot().error, "Nothing will be tried again until you enter the password.", since())}
              action={["Enter password", answer]}
            />
          </Match>
          <Match when={state() === "host_key_changed"}>
            <Line
              tone="danger"
              lock
              title="This Deco's identity has changed"
              text={join("Nothing was sent. Check it before you continue.", since())}
              action={["Review", answer]}
            />
          </Match>
        </Switch>
        <Show when={deco.problem()}>
          <Line tone="danger" title="The app could not do that" text={deco.problem()} />
        </Show>
      </div>
      <div role="status">
        <Switch>
          <Match when={state() === "server_gone"}>
            <Line tone="warn" title="Server not reachable" text={join("This page tries again by itself.", since())} />
          </Match>
          <Match when={state() === "stale"}>
            <Line
              tone="warn"
              title="This data may be out of date"
              text={
                <>
                  Last updated {deco.view().time}
                  {/* It changes every minute, which nobody wants to hear. */}
                  <span aria-hidden="true">, {ago(deco.snapshot().pulled_at_unix, deco.now())}</span>.
                </>
              }
              action={["Refresh", deco.refresh]}
            />
          </Match>
          <Match when={state() === "paused"}>
            <Line
              tone="info"
              title="Paused"
              text={join("The TP-Link Deco app can sign in now.", since())}
              action={["Resume", deco.resume]}
            />
          </Match>
          <Match when={state() === "waiting"}>
            <Line
              tone="warn"
              title="The TP-Link Deco app is using the Deco"
              text={
                <>
                  <Countdown /> {since()}
                </>
              }
              action={["Pause", deco.pause]}
            />
          </Match>
          <Match when={state() === "unreachable"}>
            <Line
              tone="warn"
              title="Can't reach your Deco"
              text={join(UNREACHABLE_ADVICE, since())}
              action={["Try again", () => tryAgain(deco)]}
            />
          </Match>
        </Switch>
        <Show when={!deco.problem() && deco.snapshot().sync_summary}>
          <Line
            tone="warn"
            title="Some information could not be read"
            text={deco.snapshot().sync_summary}
            action={["View log", () => deco.showLog("log")]}
          />
        </Show>
      </div>
    </div>
  )
}

const join = (...sentences: string[]) => sentences.filter(Boolean).join(" ")

function Line(props: {
  tone: "info" | "warn" | "danger"
  /** About who is on the other side, not about something that broke. */
  lock?: boolean
  title: string
  text: JSX.Element
  action?: [label: string, run: () => void]
}) {
  return (
    <Alert
      variant={props.tone}
      // The container around it has the role.
      role="none"
      class="border-b border-border px-7 py-2.5 phone:mb-2.5 phone:flex-wrap phone:items-start phone:rounded-[10px] phone:border-0 phone:px-3.5 phone:py-3"
    >
      <Switch fallback={<IconWarning />}>
        <Match when={props.lock}>
          <IconLock />
        </Match>
        <Match when={props.tone === "info"}>
          <IconInfo />
        </Match>
      </Switch>
      <AlertDescription class="text-pretty wrap-anywhere phone:basis-[calc(100%-29px)] phone:grow-0">
        <AlertTitle class="phone:block">{props.title}</AlertTitle> {props.text}
      </AlertDescription>
      <Show when={props.action}>
        {(action) => (
          <AlertAction class="phone:w-full">
            <Button variant="outline" class="phone:w-full" onClick={() => action()[1]()}>
              {action()[0]}
            </Button>
          </AlertAction>
        )}
      </Show>
    </Alert>
  )
}
