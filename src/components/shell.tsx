import { Match, onSettled, Show, Switch } from "solid-js"
import { Find } from "~/components/find"
import { Menu, PageBar } from "~/components/page-bar"
import { Placeholders } from "~/components/placeholders"
import { createOverflow } from "~/components/scroll-region"
import { Strip } from "~/components/strip"
import { PAGES } from "~/lib/pages"
import { onWeb } from "~/lib/platform"
import { About } from "~/pages/about"
import { Apps } from "~/pages/apps"
import { Devices } from "~/pages/devices"
import { Gate } from "~/pages/gate"
import { ListPage } from "~/pages/list"
import { LogPage } from "~/pages/log"
import { Messages } from "~/pages/messages"
import { Network } from "~/pages/network"
import { Settings } from "~/pages/settings"
import { ConnectionPanel } from "~/panels/connection"
import { DecoPanel } from "~/panels/deco"
import { DevicePanel } from "~/panels/device"
import { createDeco, DecoContext, useDeco } from "~/state"

export function App() {
  return (
    <DecoContext value={createDeco()}>
      <Shell />
    </DecoContext>
  )
}

function Shell() {
  const deco = useDeco()
  onSettled(() => {
    let inFront = deco.inFront()
    const onKeyFirst = () => {
      inFront = deco.inFront()
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return
      if (event.key === "Escape") return deco.escape(inFront)
      // In a browser the other keys belong to the browser.
      if (onWeb) return
      const command = event.ctrlKey || event.metaKey
      const key = event.key.toLowerCase()
      if (event.key === "F5" || (command && key === "r")) {
        // The webview would load the page again and lose everything on it.
        event.preventDefault()
        deco.refresh()
      } else if (deco.stage() === "gate" || !command || event.altKey || event.shiftKey) {
        return
      } else if (key === "f") {
        event.preventDefault()
        deco.setFindOpen(true)
      } else if (Number(key) >= 1 && Number(key) <= PAGES.length) {
        event.preventDefault()
        deco.go(PAGES[Number(key) - 1].id)
      }
    }
    window.addEventListener("keydown", onKeyFirst, { capture: true })
    window.addEventListener("keydown", onKey)
    return () => {
      window.removeEventListener("keydown", onKeyFirst, { capture: true })
      window.removeEventListener("keydown", onKey)
    }
  })

  return (
    <div class={["shell", { past: deco.past() }]}>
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
      <PageBar />
      <Show when={deco.stage() !== "gate" && !deco.phone()}>
        <Strip />
      </Show>
      <div class="wrap">
        <Content />
        <Show when={deco.stage() === "pages"}>
          <ChosenPanel />
        </Show>
      </div>
      <Show when={deco.stage() !== "gate" && deco.phone() && !deco.keyboardOpen()}>
        <Menu />
      </Show>
      <Show when={deco.stage() !== "gate"}>
        <Find />
      </Show>
    </div>
  )
}

function Content() {
  const deco = useDeco()
  let content!: HTMLElement
  let inner!: HTMLDivElement
  const scrolls = createOverflow(
    () => content,
    () => inner,
  )
  /** A row that the keyboard reaches behind the panel would not be seen: the panel gives way. */
  const uncover = (event: FocusEvent) => {
    const row = event.target as HTMLElement
    const panel = document.querySelector(".panel[data-over]")
    if (!panel || deco.phone() || row === content || !row.matches(":focus-visible")) return
    if (row.getBoundingClientRect().right > panel.getBoundingClientRect().left) {
      deco.closePanel()
      row.focus()
    }
  }
  return (
    <main
      ref={content}
      id="content"
      tabindex={scrolls() ? 0 : -1}
      class="stage"
      // On a phone the panel covers the page, so nothing under it can be reached.
      inert={deco.phone() && deco.chosen() !== null}
      onFocusIn={uncover}
    >
      <div ref={inner}>
        <Show when={deco.stage() !== "gate" && deco.phone()}>
          <Strip />
        </Show>
        <Page />
      </div>
    </main>
  )
}

function Page() {
  const deco = useDeco()
  const list = () => {
    const sub = deco.sub()
    return sub?.kind === "list" ? sub.list : undefined
  }
  return (
    <Switch fallback={<Network />}>
      <Match when={deco.sub()?.kind === "about"}>
        <About />
      </Match>
      <Match when={deco.sub()?.kind === "log"}>
        <LogPage />
      </Match>
      <Match when={deco.stage() === "gate"}>
        <Gate />
      </Match>
      <Match when={deco.stage() === "placeholders"}>
        <Placeholders page={deco.page()} />
      </Match>
      <Match when={deco.sub()?.kind === "apps"}>
        <Apps />
      </Match>
      <Match when={list()}>{(id) => <ListPage id={id()} />}</Match>
      <Match when={deco.page() === "devices"}>
        <Devices />
      </Match>
      <Match when={deco.page() === "settings"}>
        <Settings />
      </Match>
      <Match when={deco.page() === "messages"}>
        <Messages />
      </Match>
    </Switch>
  )
}

/** A new item gets a new panel, so that it starts at the top. */
function ChosenPanel() {
  const deco = useDeco()
  const key = (kind: "device" | "deco") => {
    const chosen = deco.chosen()
    return chosen?.kind === kind ? chosen.key : undefined
  }
  return (
    <Switch>
      <Match when={deco.chosen()?.kind === "connection"}>
        <ConnectionPanel />
      </Match>
      <Match when={key("device")} keyed>
        {(it) => <DevicePanel key={it} />}
      </Match>
      <Match when={key("deco")} keyed>
        {(it) => <DecoPanel key={it} />}
      </Match>
    </Switch>
  )
}
