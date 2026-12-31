import type { JSX } from "@solidjs/web"
import { For, Show } from "solid-js"
import {
  type Icon,
  IconAbout,
  IconChevronRight,
  IconClients,
  IconConnection,
  IconDeco,
  IconInternet,
  IconLocalNetwork,
  IconMessages,
  IconMore,
  IconOverview,
  IconSecurity,
  IconThemeDark,
  IconThemeLight,
  IconThemeSystem,
  IconWifi,
} from "~/components/icons"
import { StatusDot } from "~/components/parts"
import { Tooltip, TooltipContent, TooltipTrigger } from "~/components/ui/tooltip"
import { NAV, SCREENS, type ScreenId, type Tab } from "~/lib/nav"
import { APPEARANCES, type Appearance, type Deco, useDeco } from "~/state"

const ICONS: Record<ScreenId, Icon> = {
  overview: IconOverview,
  clients: IconClients,
  units: IconDeco,
  wifi: IconWifi,
  internet: IconInternet,
  "local-network": IconLocalNetwork,
  security: IconSecurity,
  messages: IconMessages,
  connection: IconConnection,
  about: IconAbout,
}

const isMac = /Mac/.test(navigator.platform)

function shortcut(id: ScreenId): string {
  const digit = (SCREENS.findIndex((screen) => screen.id === id) + 1) % 10
  return isMac ? `⌘${digit}` : `Ctrl+${digit}`
}

const unread = (deco: Deco) => deco.snapshot().messages.filter((message) => !message.read).length

/** What a screen reader hears for an item, its badge included. */
function itemName(deco: Deco, id: ScreenId, label: string): string {
  if (id === "messages" && unread(deco) > 0) return `${label}, ${unread(deco)} unread`
  if (id === "connection" && deco.view().attention) return `${label}, needs attention`
  return label
}

function ItemBadge(props: { id: ScreenId; small: boolean }) {
  const deco = useDeco()
  const count = () => (props.id === "messages" ? unread(deco) : 0)
  const place = () => (props.small ? "absolute top-1.5 right-1.5" : "ml-auto")
  return (
    <>
      <Show when={count() > 0}>
        <Show when={props.small} fallback={<span class="ml-auto text-xs font-semibold">{count() > 99 ? "99+" : count()}</span>}>
          <StatusDot tone="warn" class={place()} />
        </Show>
      </Show>
      <Show when={props.id === "connection" && deco.view().attention}>{(tone) => <StatusDot tone={tone()} class={place()} />}</Show>
    </>
  )
}

export function Sidebar() {
  const deco = useDeco()
  return (
    <div class="flex h-full min-h-0 flex-col border-r border-sidebar-border bg-sidebar pt-[env(safe-area-inset-top)] pl-[env(safe-area-inset-left)] text-sidebar-foreground">
      <div class={["flex h-14 shrink-0 items-center gap-3", deco.rail() ? "justify-center" : "pl-5"]}>
        <span class="flex size-5 items-center justify-center rounded-sm bg-brand text-brand-foreground">
          <IconDeco size={14} />
        </span>
        <Show when={!deco.rail()}>
          <span class="text-[0.9375rem]/5 font-semibold">Deco</span>
        </Show>
      </div>
      <nav aria-label="Main" class="min-h-0 flex-1 overflow-y-auto overscroll-contain pb-2">
        <For each={NAV}>
          {(group) => (
            <>
              <Show when={group.label && !deco.rail()}>
                <h2 class="px-5 pt-3 pb-1 text-xs font-medium text-muted-foreground">{group.label}</h2>
              </Show>
              <For each={group.items}>{(item) => <NavItem id={item.id} label={item.label} />}</For>
            </>
          )}
        </For>
      </nav>
      <SidebarFooter />
    </div>
  )
}

function NavItem(props: { id: ScreenId; label: string }) {
  const deco = useDeco()
  const current = () => deco.place().screen === props.id
  const Shape = ICONS[props.id]
  const button = (rest: JSX.ButtonHTMLAttributes<HTMLButtonElement>) => (
    <button
      {...rest}
      type="button"
      aria-label={itemName(deco, props.id, props.label)}
      aria-current={current() ? "page" : undefined}
      onClick={() => deco.open(props.id)}
      class={[
        "relative mx-2 flex h-9 w-[calc(100%-1rem)] items-center gap-3 rounded-md px-3 text-left transition-colors duration-120 ease-out hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent pointer-coarse:h-12",
        deco.rail() && "justify-center px-0 pointer-coarse:mx-auto pointer-coarse:w-12",
        current() && "marker bg-sidebar-accent font-semibold before:inset-y-2 before:left-0 before:w-[3px]",
      ]}
    >
      <Shape class={current() ? "text-foreground" : "text-muted-foreground"} />
      <Show when={!deco.rail()}>
        <span class="truncate">{props.label}</span>
      </Show>
      <ItemBadge id={props.id} small={deco.rail()} />
    </button>
  )
  return (
    <Show when={deco.rail()} fallback={button({ title: `${props.label} (${shortcut(props.id)})` })}>
      <Tooltip>
        <TooltipTrigger render={(part) => button(part as JSX.ButtonHTMLAttributes<HTMLButtonElement>)} />
        <TooltipContent side="right">{`${props.label} (${shortcut(props.id)})`}</TooltipContent>
      </Tooltip>
    </Show>
  )
}

/** Where the app is connected, for whom, and how the app looks. */
function SidebarFooter() {
  const deco = useDeco()
  return (
    <div
      class={[
        "shrink-0 border-t border-sidebar-border px-2 pt-2 pb-[max(--spacing(2),env(safe-area-inset-bottom))]",
        deco.rail() && "pointer-coarse:px-[3.5px]",
      ]}
    >
      <Show when={!deco.rail()}>
        <Account />
      </Show>
      <AppearanceControl vertical={deco.rail()} />
    </div>
  )
}

function Account() {
  const deco = useDeco()
  const host = () => deco.snapshot().host || deco.login()?.host
  return (
    <div class="px-3 pb-2 text-xs text-muted-foreground">
      <Show when={host()}>{(text) => <p class="truncate" title={text()}>{text()}</p>}</Show>
      <Show when={deco.login()?.email}>{(text) => <p class="truncate" title={text()}>{text()}</p>}</Show>
    </div>
  )
}

const LOOKS: Record<Appearance, [string, Icon]> = {
  system: ["System", IconThemeSystem],
  light: ["Light", IconThemeLight],
  dark: ["Dark", IconThemeDark],
}

function AppearanceControl(props: { vertical?: boolean }) {
  const deco = useDeco()
  return (
    <div
      role="radiogroup"
      aria-label="Appearance"
      class={["flex gap-0.5 rounded-md bg-accent p-0.5", props.vertical && "flex-col pointer-coarse:p-0"]}
    >
      <For each={APPEARANCES}>
        {(value) => {
          const [name, Shape] = LOOKS[value]
          return (
            <label
              title={name}
              class={[
                "relative flex h-7 items-center justify-center rounded-sm text-muted-foreground has-checked:bg-segment-thumb has-checked:text-foreground has-checked:inset-ring has-checked:inset-ring-nav-marker has-focus-visible:outline-2 has-focus-visible:outline-ring pointer-coarse:h-12",
                !props.vertical && "flex-1",
              ]}
            >
              <input
                type="radio"
                name="appearance"
                aria-label={name}
                checked={deco.appearance() === value}
                onChange={() => deco.setAppearance(value)}
                class="absolute inset-0 m-0 size-full cursor-default appearance-none outline-none"
              />
              <Shape size={16} class="pointer-events-none" />
            </label>
          )
        }}
      </For>
    </div>
  )
}

// Phones

const TABS: { id: Tab; label: string; icon: Icon }[] = [
  { id: "overview", label: "Overview", icon: IconOverview },
  { id: "clients", label: "Clients", icon: IconClients },
  { id: "more", label: "More", icon: IconMore },
]

export function BottomBar() {
  const deco = useDeco()
  const news = () => {
    const parts = []
    if (unread(deco) > 0) parts.push(`${unread(deco)} unread ${unread(deco) === 1 ? "message" : "messages"}`)
    if (deco.view().attention) parts.push("connection needs attention")
    return parts
  }
  return (
    <nav
      aria-label="Main"
      class="flex shrink-0 border-t border-sidebar-border bg-sidebar pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]"
    >
      <For each={TABS}>
        {(tab) => {
          const current = () => deco.tab() === tab.id
          const Shape = tab.icon
          return (
            <button
              type="button"
              aria-label={tab.id === "more" ? [tab.label, ...news()].join(", ") : tab.label}
              aria-current={current() ? "page" : undefined}
              onClick={() => deco.chooseTab(tab.id)}
              class={[
                "relative flex h-14 flex-1 flex-col items-center justify-center gap-1 text-xs focus-visible:-outline-offset-2 active:bg-accent",
                current()
                  ? "marker font-semibold before:inset-x-6 before:top-0 before:h-[3px]"
                  : "text-muted-foreground",
              ]}
            >
              <span class="relative">
                <Shape size={22} />
                <Show when={tab.id === "more" && news().length > 0}>
                  <StatusDot tone={deco.view().attention ?? "warn"} class="absolute -top-0.5 -right-2" />
                </Show>
              </span>
              {tab.label}
            </button>
          )
        }}
      </For>
    </nav>
  )
}

/** The screens that have no tab of their own. */
export function MoreList() {
  const deco = useDeco()
  const inMore = (id: ScreenId) => id !== "overview" && id !== "clients"
  return (
    <>
      <For each={NAV}>
        {(group) => (
          <section>
            <Show when={group.label}>
              <h2 class="pt-5 pb-1 text-xs font-medium text-muted-foreground">{group.label}</h2>
            </Show>
            <ul>
              <For each={group.items.filter((item) => inMore(item.id))}>
                {(item) => {
                  const Shape = ICONS[item.id]
                  return (
                    <li class="border-b border-border last:border-b-0">
                      <button
                        type="button"
                        data-opener={item.id}
                        aria-label={itemName(deco, item.id, item.label)}
                        onClick={() => deco.push({ screen: item.id })}
                        class="flex min-h-13 w-full items-center gap-3 text-left focus-visible:-outline-offset-2 active:bg-accent"
                      >
                        <Shape class="text-muted-foreground" />
                        <span class="min-w-0 flex-1 truncate">{item.label}</span>
                        <ItemBadge id={item.id} small={false} />
                        <IconChevronRight class="shrink-0 text-muted-foreground" />
                      </button>
                    </li>
                  )
                }}
              </For>
            </ul>
          </section>
        )}
      </For>
      <div class="mt-6 border-t border-border pt-4 sm:max-w-80">
        <Account />
        <AppearanceControl />
      </div>
    </>
  )
}
