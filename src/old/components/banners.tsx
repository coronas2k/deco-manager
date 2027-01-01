import type { JSX } from "@solidjs/web"
import { For, Match, Show, Switch } from "solid-js"
import { Countdown } from "~/old/components/countdown"
import { IconError, IconInfo, IconLock, IconWarning } from "~/old/components/icons"
import { Button } from "~/old/components/ui/button"
import { UNREACHABLE_ADVICE } from "~/lib/connection"
import { useDeco } from "~/old/state"

/**
 * At most two: one about the connection, and one about a refused step or missing
 * values. Both containers are always there, so that a new banner is read out.
 */
export function Banners() {
  const deco = useDeco()
  const state = () => deco.view().state
  const onConnection = () => deco.place().screen === "connection"
  const since = () => (deco.view().time ? `Showing data from ${deco.view().time}.` : "")
  const toConnection = () => deco.push({ screen: "connection" })
  /** The Connection screen offers these steps itself. */
  const elsewhere = (...actions: Action[]) => (onConnection() ? [] : actions)
  return (
    <div class="page-x">
      <div role="alert">
        <Switch>
          <Match when={state() === "failed"}>
            <Banner
              tone="danger"
              title="Connection failed"
              text={join(deco.snapshot().error, since())}
              actions={elsewhere(["Go to Connection", toConnection])}
            />
          </Match>
          <Match when={state() === "locked"}>
            <Banner
              tone="danger"
              locked
              title="Sign-in stopped"
              text={join(deco.snapshot().error, STOPPED)}
              actions={elsewhere(["Enter password", toConnection])}
            />
          </Match>
          <Match when={state() === "host_key_changed"}>
            <Banner
              tone="danger"
              locked
              title="This Deco's identity has changed"
              text="Nothing was sent. Check it on the Connection screen before you continue."
              actions={elsewhere(["Review", toConnection])}
            />
          </Match>
          <Match when={state() === "unsupported"}>
            <Banner
              tone="danger"
              title="This Deco is not supported"
              text="It accepts only a TLS connection, which this app cannot use yet."
              actions={elsewhere(["Go to Connection", toConnection])}
            />
          </Match>
        </Switch>
        <Show when={deco.problem()}>
          <Banner tone="danger" title="The app could not do that" text={deco.problem()} />
        </Show>
      </div>
      <div role="status">
        <Switch>
          <Match when={state() === "server_gone"}>
            <Banner tone="warn" title="Server not reachable" text={join("This page tries again by itself.", since())} />
          </Match>
          <Match when={state() === "stale"}>
            <Banner
              tone="warn"
              title="This data may be out of date"
              text={`Last updated ${deco.view().time}.`}
              actions={[["Refresh", deco.refresh]]}
            />
          </Match>
          <Match when={state() === "paused"}>
            <Banner
              tone="info"
              title="Paused"
              text={join("The TP-Link Deco app can sign in now.", since())}
              actions={elsewhere(["Resume", deco.resume])}
            />
          </Match>
          <Match when={state() === "waiting"}>
            <Banner
              tone="warn"
              title="The TP-Link Deco app is using the Deco"
              text={
                <>
                  <Countdown /> {since()}
                </>
              }
              actions={elsewhere(["Pause", deco.pause])}
            />
          </Match>
          <Match when={state() === "unreachable"}>
            <Banner
              tone="warn"
              title="Can't reach your Deco"
              text={join(UNREACHABLE_ADVICE, since())}
              actions={elsewhere(["Try again", deco.resume])}
            />
          </Match>
        </Switch>
        <Show when={!deco.problem() && deco.snapshot().sync_summary}>
          <Banner
            tone="warn"
            title="Some information could not be read"
            text={deco.snapshot().sync_summary}
            actions={elsewhere(["View call log", toConnection])}
          />
        </Show>
      </div>
    </div>
  )
}

const STOPPED =
  "Nothing will be tried again until you enter the password, because repeated attempts can lock the account."

const join = (...sentences: string[]) => sentences.filter(Boolean).join(" ")

type Action = [label: string, run: () => void]

const SURFACE = { danger: "bg-danger-surface", warn: "bg-warn-surface", info: "bg-info-surface" }
const INK = { danger: "text-destructive", warn: "text-warn", info: "text-brand-text" }

function Banner(props: {
  tone: keyof typeof SURFACE
  /** About who is on the other side, not about something that broke. */
  locked?: boolean
  title: string
  text: JSX.Element
  actions?: Action[]
}) {
  return (
    <div
      class={["mt-3 flex flex-col gap-3 rounded-lg px-4 py-3 pane:flex-row pane:items-center", SURFACE[props.tone]]}
    >
      <div class="flex min-w-0 flex-1 gap-3">
        <span class={["pt-[calc((1lh-1rem)/2)]", INK[props.tone]]}>
          <Switch fallback={<IconWarning size={16} />}>
            <Match when={props.locked}>
              <IconLock size={16} />
            </Match>
            <Match when={props.tone === "danger"}>
              <IconError size={16} />
            </Match>
            <Match when={props.tone === "info"}>
              <IconInfo size={16} />
            </Match>
          </Switch>
        </span>
        <div class="min-w-0">
          <p class="font-semibold">{props.title}</p>
          <p class="max-w-prose wrap-anywhere">{props.text}</p>
        </div>
      </div>
      <Show when={props.actions?.length}>
        <div class="flex shrink-0 flex-wrap gap-2 self-start pane:self-center">
          <For each={props.actions} keyed={false}>
            {(action) => (
              <Button variant="outline" onClick={() => action()[1]()}>
                {action()[0]}
              </Button>
            )}
          </For>
        </div>
      </Show>
    </div>
  )
}
