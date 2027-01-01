import { Match, Show, Switch } from "solid-js"
import { IconInfo, IconLock, IconWarning } from "~/components/icons"
import { Alert, AlertAction, AlertDescription, AlertTitle } from "~/components/ui/alert"
import { Button } from "~/components/ui/button"
import { NO_ANSWER } from "~/data"
import { countdown } from "~/lib/format"
import { type Flow, useFlow } from "~/state"

export const ADVICE =
  "Connect to your home Wi-Fi and try again. If you are at home, check that Deco may use the local network in the system settings."

interface Message {
  tone: "info" | "warn" | "danger"
  lock?: boolean
  title: string
  text?: string
  /** The time of the reading on screen does not follow the text. */
  timeless?: boolean
  action?: [label: string, run: () => void]
}

function messageFor(flow: Flow): Message | undefined {
  const enter = () => flow.showReading(false)
  switch (flow.ui.state) {
    case "paused":
      return { tone: "info", title: "Paused", text: "The TP-Link Deco app can sign in now.", action: ["Resume", flow.renew] }
    case "old":
      return { tone: "warn", title: "This data may be out of date", text: `Last updated ${flow.time()}, 12 minutes ago.`, timeless: true, action: ["Refresh", flow.renew] }
    case "locked":
      return { tone: "danger", lock: true, title: "Sign-in stopped", text: "The Deco refused the email or password. Nothing will be tried again until you enter the password.", action: ["Enter password", enter] }
    case "waiting":
      return { tone: "warn", title: "The TP-Link Deco app is using the Deco", action: ["Pause", flow.pause] }
    case "unreachable":
      return { tone: "warn", title: "Can't reach your Deco", text: ADVICE, action: ["Try again", flow.retry] }
    case "failed":
      return { tone: "danger", title: "Connection failed", text: NO_ANSWER, action: ["Try again", flow.retry] }
    case "identity":
      return { tone: "danger", lock: true, title: "This Deco's identity has changed", text: "Nothing was sent. Check it before you continue.", action: ["Review", enter] }
    case "server":
      return { tone: "warn", title: "Server not reachable", text: "This page tries again by itself." }
    case "partial":
      return { tone: "warn", title: "Some information could not be read", text: "Could not read: UPnP, Address reservations.", timeless: true, action: ["View log", flow.showLog] }
    default:
      return undefined
  }
}

/** One line under the page bar, on every page, while the reading is not live or not complete. */
export function Strip() {
  const flow = useFlow()
  const message = () => messageFor(flow)
  return (
    <Show when={message()}>
      {(it) => (
        <Alert
          variant={it().tone}
          class="border-b border-border px-7 py-2.5 phone:mx-4 phone:mb-2.5 phone:flex-wrap phone:items-start phone:rounded-[10px] phone:border-0 phone:px-3.5 phone:py-3"
        >
          <Switch fallback={<IconWarning />}>
            <Match when={it().lock}>
              <IconLock />
            </Match>
            <Match when={it().tone === "info"}>
              <IconInfo />
            </Match>
          </Switch>
          <AlertDescription class="text-pretty phone:basis-[calc(100%-29px)] phone:grow-0">
            <AlertTitle class="phone:block">{it().title}</AlertTitle>{" "}
            <Show when={flow.ui.state === "waiting"} fallback={it().text}>
              <Countdown />
            </Show>
            <Show when={!it().timeless}> Showing data from {flow.time()}.</Show>
          </AlertDescription>
          <Show when={it().action}>
            {(action) => (
              <AlertAction class="phone:w-full">
                <Button variant="outline" class="phone:w-full" onClick={() => action()[1]()}>
                  {action()[0]}
                </Button>
              </AlertAction>
            )}
          </Show>
        </Alert>
      )}
    </Show>
  )
}

/** When the app tries again. A screen reader hears it once, not every second. */
export function Countdown() {
  const flow = useFlow()
  return (
    <>
      <span aria-hidden="true">Trying again in {countdown(flow.ui.retryIn)}.</span>
      <span class="sr-only">Trying again soon.</span>
    </>
  )
}

/** The red note on a page without a menu. */
export function Note(props: { lock?: boolean; title: string; text: string }) {
  return (
    <Alert variant="danger" class="items-start rounded-[10px] px-3.5 py-3">
      <Show when={props.lock} fallback={<IconWarning class="mt-0.5" />}>
        <IconLock class="mt-0.5" />
      </Show>
      <AlertDescription>
        <AlertTitle class="block">{props.title}</AlertTitle>
        {props.text}
      </AlertDescription>
    </Alert>
  )
}
