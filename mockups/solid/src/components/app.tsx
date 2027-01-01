import { createMemo, For, Match, Show, Switch } from "solid-js"
import { Devices } from "~/components/devices"
import { Find } from "~/components/find"
import { FlowView, Highlight } from "~/components/flow"
import { Gate } from "~/components/gate"
import { Log } from "~/components/log"
import { MockBar } from "~/components/mock-bar"
import { PageBar } from "~/components/page-bar"
import { Panel } from "~/components/panel"
import { BackButton } from "~/components/parts"
import { Settings } from "~/components/settings"
import { Strip } from "~/components/strip"
import { Skeleton } from "~/components/ui/skeleton"
import { MESSAGES } from "~/data"
import { rate } from "~/lib/format"
import { createFlow, FlowContext, useFlow } from "~/state"

export function App() {
  return (
    <FlowContext value={createFlow()}>
      <Shell />
    </FlowContext>
  )
}

function Shell() {
  const flow = useFlow()
  /** Without a menu only the log and About have a page of their own. */
  const alone = () => flow.gated() && flow.ui.screen !== "log" && flow.ui.screen !== "about"
  return (
    <>
      <PageBar />
      <Show when={!flow.gated()}>
        <Strip />
      </Show>
      <Show when={!alone()} fallback={<Gate />}>
        <main class={["wrap", { past: flow.past() }]}>
          <div class="stage">
            <Show when={flow.ui.state !== "first"} fallback={<FirstReading />}>
              <Switch fallback={<Network />}>
                <Match when={flow.ui.screen === "devices"}>
                  <Devices />
                </Match>
                <Match when={flow.ui.screen === "settings"}>
                  <Settings />
                </Match>
                <Match when={flow.ui.screen === "messages"}>
                  <Messages />
                </Match>
                <Match when={flow.ui.screen === "log"}>
                  <div class="page log-area max-w-160">
                    <BackButton />
                    <h1 class="mb-1">Log</h1>
                    <Log />
                  </div>
                </Match>
                <Match when={flow.ui.screen === "about"}>
                  <About />
                </Match>
              </Switch>
            </Show>
          </div>
          <Show when={!flow.gated()}>
            <Panel />
          </Show>
        </main>
      </Show>
      <Show when={!flow.gated()}>
        <Find />
      </Show>
      <Show when={!flow.bare}>
        <MockBar />
      </Show>
    </>
  )
}

function Network() {
  const flow = useFlow()
  const verdict = createMemo((): { tone: string; title: string; text: string } => {
    const count = `${flow.unitsOnline()} Decos, ${flow.online().length} of ${flow.home.clients.length} devices`
    if (flow.past()) {
      return { tone: "idle", title: `Internet was online at ${flow.time()}`, text: `${flow.unitsOnline()} Decos and ${flow.online().length} of ${flow.home.clients.length} devices were online.` }
    }
    switch (flow.ui.state) {
      case "ap":
        return { tone: "ok", title: "Everything is online", text: `${count}. The Decos work as access points.` }
      case "down":
        return { tone: "bad", title: "The internet is down", text: "The Decos work, but Main Hall has no connection to the internet." }
      case "deco":
        return { tone: "warn", title: "Loft is offline", text: "The internet works. The devices on Loft have no connection." }
      default:
        return { tone: "ok", title: "Everything is online", text: count }
    }
  })
  const total = (of: typeof flow.down) => {
    const sum = flow.total(flow.home.units[0].id, of)
    return sum ? rate(sum) : "-- Mbps"
  }
  return (
    <>
      <div class="summary">
        <div>
          <h1>
            <span class="status-dot" data-tone={verdict().tone} />
            {verdict().title}
          </h1>
          <p>{verdict().text}</p>
        </div>
        <dl class={["figures", { muted: flow.past() }]}>
          <div>
            <dt>{flow.ap() ? "Main Deco download" : "Download"}</dt>
            <dd>{total(flow.down)}</dd>
          </div>
          <div>
            <dt>{flow.ap() ? "Main Deco upload" : "Upload"}</dt>
            <dd>{total(flow.up)}</dd>
          </div>
        </dl>
      </div>
      <FlowView />
      <Highlight />
    </>
  )
}

/** Only while the very first reading is on its way: the shape of the flow. */
function FirstReading() {
  return (
    <div aria-busy="true">
      <span class="sr-only" role="status">
        Loading
      </span>
      <Skeleton class="mb-2 h-6 w-52" />
      <Skeleton class="mb-9 h-4 w-40" />
      <div class="grid grid-cols-3 gap-9 phone:grid-cols-1">
        <For each={[0, 1, 2]}>
          {() => (
            <div>
              <div class="flex items-center">
                <Skeleton class="size-10 rounded-[10px]" />
                <Skeleton class="h-0.5 flex-1 rounded-none phone:hidden" />
              </div>
              <div class="mt-5 grid gap-5 pl-10">
                <For each={[0, 1, 2]}>{() => <Skeleton class="h-4" />}</For>
              </div>
            </div>
          )}
        </For>
      </div>
    </div>
  )
}

function Messages() {
  return (
    <div class="page max-w-190">
      <h1>Messages</h1>
      <ul class="mt-4">
        <For each={MESSAGES}>
          {(it) => (
            <li class="row">
              <span>
                <span class={it.unread ? "font-semibold" : undefined}>{it.title}</span>
                <small>{it.text}</small>
              </span>
              <span class="value">
                {it.unread ? "New, " : ""}
                {it.time}
              </span>
            </li>
          )}
        </For>
      </ul>
    </div>
  )
}

function About() {
  const flow = useFlow()
  const rows = (): [string, string][] => [
    ["Version", "0.2.0"],
    ["Settings it can change", ["Night mode for the lights", "Fast roaming", "Beamforming", ...(flow.ap() ? [] : ["Client isolation", "UPnP", "SIP helper"])].join(", ")],
    ["Data source", "TMP channel over SSH"],
    ["Refresh", flow.ui.autoRefresh ? "When it connects, every 30 s, and when you press Refresh. The client list every 2 min." : "When it connects and when you press Refresh."],
  ]
  return (
    <div class="page max-w-160">
      <BackButton />
      <h1>About Deco</h1>
      <p class="mt-2.5 mb-5 max-w-[62ch]">
        Deco shows information from your router. It changes only the settings listed here, and only when you use their switch.
      </p>
      <dl>
        <For each={rows()}>
          {([label, value]) => (
            <div class="row about-row">
              <dt>{label}</dt>
              <dd class="value">{value}</dd>
            </div>
          )}
        </For>
      </dl>
    </div>
  )
}
