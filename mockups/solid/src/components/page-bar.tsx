import { For, Show } from "solid-js"
import { type Icon, IconDevices, IconMessages, IconNetwork, IconPause, IconRefresh, IconSearch, IconSettings } from "~/components/icons"
import { IconButton } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { Kbd } from "~/components/ui/kbd"
import { MESSAGES } from "~/data"
import { type Screen, useFlow } from "~/state"

/** At most four: a phone has no room for more. */
const MENU: { screen: Screen; label: string; icon: Icon }[] = [
  { screen: "home", label: "Network", icon: IconNetwork },
  { screen: "devices", label: "Devices", icon: IconDevices },
  { screen: "settings", label: "Settings", icon: IconSettings },
  { screen: "messages", label: "Messages", icon: IconMessages },
]
const unread = MESSAGES.filter((it) => it.unread).length

export function PageBar() {
  const flow = useFlow()
  return (
    <header class="page-bar">
      <span class="logo">Deco</span>
      <Show when={!flow.gated()} fallback={<div class="meta ml-auto"><Status /></div>}>
        <nav class="menu" aria-label="Pages">
          <For each={MENU}>{(it) => <MenuItem {...it} />}</For>
        </nav>
        <Button
          variant="outline"
          aria-label="Find anything"
          class="ml-auto h-8.5 min-h-0 w-[min(240px,22vw)] min-w-8.5 shrink justify-start overflow-hidden border-border px-2.5 font-normal text-muted-foreground hover:border-input hover:bg-background max-[1001px]:w-8.5 max-[1001px]:justify-center max-[1001px]:px-0 phone:h-12 phone:min-h-0 phone:w-12 phone:border-0 tablet:relative tablet:h-9 tablet:min-h-9! tablet:overflow-visible tablet:max-[1001px]:w-9 tablet:after:absolute tablet:after:-inset-1.75"
          onClick={() =>
            flow.setUi((d) => {
              d.find = true
            })
          }
        >
          <IconSearch size={16} />
          <span class="max-[1001px]:hidden">Find anything</span>
          <Kbd class="ml-auto max-[1001px]:hidden">Ctrl F</Kbd>
        </Button>
        <div class="meta">
          <Status />
          <Show when={!flow.past() && flow.ui.state !== "first"}>
            <IconButton icon={IconPause} label="Pause and let the TP-Link Deco app connect" class="phone:hidden" onClick={flow.pause} />
            <IconButton
              icon={IconRefresh}
              label="Refresh data now"
              class="pointer-coarse:-mr-3.75"
              busy={flow.ui.refreshing}
              iconClass={flow.ui.refreshing ? "animate-spin" : undefined}
              onClick={flow.refresh}
            />
          </Show>
        </div>
      </Show>
    </header>
  )
}

/** On phones the icon stands above the word, in a bar at the bottom. */
function MenuItem(props: { screen: Screen; label: string; icon: Icon }) {
  const flow = useFlow()
  const count = () => (props.screen === "messages" ? unread : 0)
  return (
    <Button
      variant="item"
      aria-label={count() ? `${props.label}, ${count()} unread` : undefined}
      aria-current={flow.ui.screen === props.screen ? "page" : undefined}
      // On a tablet it looks 36px high and takes presses on 48px. Only up and down: the next item is 2px away.
      class="gap-0 tablet:relative tablet:min-h-9 tablet:after:absolute tablet:after:inset-x-0 tablet:after:-inset-y-1.75 phone:relative phone:grid phone:flex-1 phone:justify-center phone:justify-items-center phone:gap-0.5 phone:px-0 phone:pt-1.5 phone:pb-1.25 phone:text-[14px] phone:leading-[18px] phone:current:bg-transparent"
      onClick={() => flow.show(props.screen)}
    >
      <props.icon size={21} class="hidden phone:block" />
      {props.label}
      <Show when={count()}>
        <span class="ml-1.5 font-semibold text-brand-text phone:absolute phone:top-0.5 phone:left-[calc(50%+9px)] phone:m-0 phone:min-w-4.25 phone:rounded-full phone:bg-primary phone:px-1 phone:text-center phone:text-[13px] phone:leading-[17px] phone:text-primary-foreground">
          {count()}
        </span>
      </Show>
    </Button>
  )
}

function Status() {
  const flow = useFlow()
  const text = () => (
    <>
      <span class="status-dot" data-tone={flow.status().tone} />
      <span class="font-medium text-foreground">{flow.status().word}</span>
      <Show when={!flow.gated() && flow.ui.state !== "first"}>
        <span class="updated">Updated {flow.time()}</span>
      </Show>
    </>
  )
  return (
    <Show when={!flow.gated()} fallback={<span class="flex items-center gap-2 px-2.5 py-1.5 phone:pr-0">{text()}</span>}>
      <Button
        variant="icon"
        aria-label={`Connection: ${flow.status().word}`}
        aria-pressed={flow.ui.selected === "conn" ? "true" : "false"}
        class="h-auto w-auto px-2.5 py-1.5 font-normal hover:text-muted-foreground aria-pressed:bg-accent phone:px-2 phone:last:-mr-2 pointer-coarse:w-auto"
        onClick={() => flow.select("conn")}
      >
        {text()}
      </Button>
    </Show>
  )
}
