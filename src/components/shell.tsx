import type { JSX } from "@solidjs/web"
import { Match, onSettled, Show, Switch } from "solid-js"
import { createAppearance } from "~/appearance"
import { Banners } from "~/components/banners"
import { BottomBar, MoreList, Sidebar } from "~/components/navigation"
import { PageBar } from "~/components/page-bar"
import { EmptyState, LoadingRows } from "~/components/parts"
import { createOverflow } from "~/components/scroll-region"
import { SCREENS } from "~/lib/nav"
import { onWeb } from "~/lib/platform"
import { About } from "~/screens/about"
import { Clients } from "~/screens/clients"
import { Connection } from "~/screens/connection"
import { Internet } from "~/screens/internet"
import { LocalNetwork } from "~/screens/local-network"
import { Messages } from "~/screens/messages"
import { Overview } from "~/screens/overview"
import { Security } from "~/screens/security"
import { ServerAccess } from "~/screens/server-access"
import { Units } from "~/screens/units"
import { Wifi } from "~/screens/wifi"
import { createDeco, DecoContext, useDeco } from "~/state"

export function App() {
  const look = createAppearance()
  if (!onWeb) return <Main look={look} />
  return (
    <ServerAccess>
      <Main look={look} />
    </ServerAccess>
  )
}

function Main(props: { look: ReturnType<typeof createAppearance> }) {
  return (
    <DecoContext value={createDeco(props.look)}>
      <Shell />
    </DecoContext>
  )
}

function Shell() {
  const deco = useDeco()
  onSettled(() => {
    // In a browser these keys belong to the browser.
    if (onWeb) return
    const onKey = (event: KeyboardEvent) => {
      const command = event.ctrlKey || event.metaKey
      if (event.key === "F5" || (command && event.key.toLowerCase() === "r")) {
        // The webview would load the page again and lose everything on it.
        event.preventDefault()
        deco.refresh()
      } else if (command && !event.altKey && /^\d$/.test(event.key)) {
        event.preventDefault()
        deco.open(SCREENS[(Number(event.key) + 9) % 10].id)
      } else if (command && !event.shiftKey && event.key.toLowerCase() === "f") {
        const search = document.querySelector<HTMLInputElement>("#content input[type=search]")
        if (!search) return
        event.preventDefault()
        search.focus()
        search.select()
      }
    }
    window.addEventListener("keydown", onKey)
    return () => window.removeEventListener("keydown", onKey)
  })

  return (
    <div
      class={[
        "grid h-(--app-height,100dvh)",
        deco.phone() ? "grid-cols-1" : deco.rail() ? "grid-cols-[calc(3.5rem+env(safe-area-inset-left))_minmax(0,1fr)]" : "grid-cols-[13rem_minmax(0,1fr)] wide:grid-cols-[15rem_minmax(0,1fr)]",
      ]}
    >
      <a
        href="#content"
        class="fixed top-2 left-2 z-50 -translate-y-20 rounded-md border border-border bg-popover px-3 py-2 focus:translate-y-0"
        onClick={(event) => {
          event.preventDefault()
          document.getElementById("content")?.focus()
        }}
      >
        Skip to content
      </a>
      <Show when={!deco.phone()}>
        <Sidebar />
      </Show>
      <div class="flex min-h-0 min-w-0 flex-col">
        <PageBar />
        <Banners />
        <Content />
        <Show when={deco.phone() && !deco.keyboardOpen()}>
          <BottomBar />
        </Show>
      </div>
    </div>
  )
}

function Content() {
  let content!: HTMLElement
  let inner!: HTMLDivElement
  const scrolls = createOverflow(
    () => content,
    () => inner,
  )
  return (
    <main
      ref={content}
      id="content"
      tabindex={scrolls() ? 0 : -1}
      class="scroll-area page-x min-h-0 flex-1 pt-5 pb-8 focus-visible:-outline-offset-2 wide:pt-6 wide:pb-10 has-data-split:overflow-hidden has-data-split:p-0 has-data-split:[scrollbar-gutter:auto]"
    >
      <div ref={inner} class="has-data-split:h-full">
        <Screen />
      </div>
    </main>
  )
}

function Screen() {
  const deco = useDeco()
  const screen = () => deco.place().screen
  return (
    <Switch
      fallback={
        <DataScreen>
          <Switch>
            <Match when={screen() === "overview"}>
              <Overview />
            </Match>
            <Match when={screen() === "clients"}>
              <Clients />
            </Match>
            <Match when={screen() === "units"}>
              <Units />
            </Match>
            <Match when={screen() === "wifi"}>
              <Wifi />
            </Match>
            <Match when={screen() === "internet"}>
              <Internet />
            </Match>
            <Match when={screen() === "local-network"}>
              <LocalNetwork />
            </Match>
            <Match when={screen() === "security"}>
              <Security />
            </Match>
            <Match when={screen() === "messages"}>
              <Messages />
            </Match>
          </Switch>
        </DataScreen>
      }
    >
      <Match when={screen() === "more"}>
        <MoreList />
      </Match>
      <Match when={screen() === "connection"}>
        <Connection />
      </Match>
      <Match when={screen() === "about"}>
        <About />
      </Match>
    </Switch>
  )
}

/** Shows the screen only when there is something to show on it. */
function DataScreen(props: { children: JSX.Element }) {
  const deco = useDeco()
  const state = () => deco.view().state
  const waits = () => !deco.started() || state() === "connecting" || state() === "connected" || state() === "refreshing"
  const toConnection = () => deco.push({ screen: "connection" })
  return (
    <Switch fallback={props.children}>
      <Match when={!deco.view().hasData && waits()}>
        <LoadingRows />
      </Match>
      <Match when={state() === "signed-out"}>
        <EmptyState
          title="Not connected"
          text="Sign in to your Deco to see this screen."
          action="Go to Connection"
          onAction={toConnection}
        />
      </Match>
      <Match when={!deco.view().hasData}>
        <EmptyState
          title="No data yet"
          text={state() === "failed" ? "The connection failed before anything was read." : "Nothing was read from this Deco yet."}
          action="Go to Connection"
          onAction={toConnection}
        />
      </Match>
    </Switch>
  )
}
