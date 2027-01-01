import { For, Show } from "solid-js"
import { type Icon, IconDevices, IconMessages, IconNetwork, IconPause, IconRefresh, IconSearch, IconSettings } from "~/components/icons"
import { IconButton, StatusDot } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { Kbd } from "~/components/ui/kbd"
import { PAGES, type PageId } from "~/lib/pages"
import { shortcut } from "~/lib/shortcuts"
import { useDeco } from "~/state"

const ICONS: Record<PageId, Icon> = { network: IconNetwork, devices: IconDevices, settings: IconSettings, messages: IconMessages }

export function PageBar() {
  const deco = useDeco()
  const menu = () => deco.stage() !== "gate"
  const live = () => deco.view().state === "connected" || deco.view().state === "refreshing"
  return (
    <header class="page-bar">
      <span class="logo">Deco</span>
      <Show when={menu() && !deco.phone()}>
        <Menu />
      </Show>
      <Show when={menu()}>
        <FindButton />
      </Show>
      <div class={["meta", { "ml-auto": !menu() }]}>
        <Status />
        <Show when={live()}>
          <IconButton icon={IconPause} label="Pause and let the TP-Link Deco app connect" class="phone:hidden" onClick={deco.pause} />
          <IconButton
            icon={IconRefresh}
            label="Refresh data now"
            shortcut={shortcut("R")}
            class="-mr-2 pointer-coarse:-mr-3.75"
            busy={deco.view().state === "refreshing"}
            iconClass={deco.view().state === "refreshing" ? "animate-[spin_800ms_linear_infinite]" : undefined}
            onClick={deco.refresh}
          />
        </Show>
      </div>
      <p role="status" class="sr-only">
        {deco.announcement() || (deco.view().state === "refreshing" ? "Connected" : deco.view().word)}
      </p>
    </header>
  )
}

/** In the page bar, and on phones at the bottom with the icons above the words. C-01. */
export function Menu() {
  return (
    <nav class="menu" aria-label="Main">
      <For each={PAGES}>{(it, i) => <MenuItem id={it.id} label={it.label} key={String(i() + 1)} />}</For>
    </nav>
  )
}

function MenuItem(props: { id: PageId; label: string; key: string }) {
  const deco = useDeco()
  const icon = ICONS[props.id]
  const unread = () => (props.id === "messages" ? deco.snapshot().messages.filter((it) => !it.read).length : 0)
  const count = () => (unread() > 99 ? "99+" : String(unread()))
  return (
    <Button
      variant="item"
      aria-label={unread() ? `${props.label}, ${unread()} unread` : undefined}
      aria-current={deco.page() === props.id ? "page" : undefined}
      title={shortcut(props.key)}
      // On a tablet it looks 36px high and takes presses on 48px. Only up and down: the next item is 2px away.
      class="gap-0 tablet:relative tablet:min-h-9 tablet:after:absolute tablet:after:inset-x-0 tablet:after:-inset-y-1.75 phone:relative phone:grid phone:flex-1 phone:justify-center phone:justify-items-center phone:gap-0.5 phone:px-0 phone:pt-1.5 phone:pb-1.25 phone:text-[14px] phone:leading-[18px] phone:current:bg-transparent"
      onClick={() => deco.choosePage(props.id)}
    >
      {icon({ size: 21, class: "hidden phone:block" })}
      {props.label}
      <Show when={unread()}>
        <span class="ml-1.5 font-semibold text-brand-text phone:absolute phone:top-0.5 phone:left-[calc(50%+9px)] phone:m-0 phone:min-w-4.25 phone:rounded-full phone:bg-primary phone:px-1 phone:text-center phone:text-[13px] phone:leading-[17px] phone:text-primary-foreground">
          {count()}
        </span>
      </Show>
    </Button>
  )
}

/** Looks like a field and opens the dialog of Find. On a narrow window only its icon is left. C-25. */
function FindButton() {
  const deco = useDeco()
  return (
    <Button
      variant="outline"
      aria-label="Find anything"
      class="find-button ml-auto h-8.5 min-h-0 w-[min(240px,22vw)] min-w-8.5 shrink justify-start overflow-hidden border-border px-2.5 font-normal text-muted-foreground hover:border-input hover:bg-background max-[1001px]:w-8.5 max-[1001px]:justify-center max-[1001px]:px-0 phone:h-12 phone:min-h-0 phone:w-12 phone:justify-center phone:border-0 phone:px-0 tablet:relative tablet:h-9 tablet:min-h-9! tablet:overflow-visible tablet:max-[1001px]:w-9 tablet:after:absolute tablet:after:-inset-1.75"
      onClick={() => deco.setFindOpen(true)}
    >
      <IconSearch size={16} />
      <span class="max-[1001px]:hidden phone:hidden">Find anything</span>
      <Show when={shortcut("F")}>
        <Kbd class="ml-auto max-[1001px]:hidden phone:hidden">{shortcut("F")}</Kbd>
      </Show>
    </Button>
  )
}

/** Opens the panel Connection. Without data the page itself is about that, so then it is only text. */
function Status() {
  const deco = useDeco()
  const text = () => (
    <>
      <StatusDot tone={deco.view().tone} />
      <span class="font-medium text-foreground">{deco.view().word}</span>
      <Show when={deco.view().time}>
        <span class="updated">Updated {deco.view().time}</span>
      </Show>
    </>
  )
  return (
    <Show
      when={deco.stage() === "pages"}
      fallback={
        <span data-testid="connection-status" class="flex items-center gap-2 px-2.5 py-1.5 phone:pr-0">
          {text()}
        </span>
      }
    >
      <Button
        variant="icon"
        data-testid="connection-status"
        data-opener="connection"
        aria-label={`Connection: ${deco.view().word}`}
        aria-pressed={deco.chosen()?.kind === "connection" ? "true" : "false"}
        class="h-auto w-auto px-2.5 py-1.5 font-normal hover:text-muted-foreground aria-pressed:bg-accent phone:px-2 phone:last:-mr-2 pointer-coarse:w-auto"
        onClick={() => deco.choose({ kind: "connection" })}
      >
        {text()}
      </Button>
    </Show>
  )
}
