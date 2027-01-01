import { Show } from "solid-js"
import { IconChevronLeft, IconPause, IconRefresh } from "~/old/components/icons"
import { StatusDot } from "~/old/components/parts"
import { Button } from "~/old/components/ui/button"
import { placeLabel } from "~/old/lib/nav"
import { useDeco } from "~/old/state"

export function PageBar() {
  const deco = useDeco()
  return (
    <header class="page-x flex min-h-[calc(3.5rem+env(safe-area-inset-top))] shrink-0 items-center gap-3 border-b border-border pt-[env(safe-area-inset-top)]">
      <Show when={deco.phone() && deco.trail().length > 1}>
        <BackButton />
      </Show>
      <div class="min-w-0 flex-1">
        <h1 tabindex="-1" class={["truncate font-semibold", deco.phone() ? "text-title/6" : "text-title"]}>
          {deco.title()}
        </h1>
        <Show when={deco.phone()}>
          <Status />
        </Show>
      </div>
      <Show when={!deco.phone()}>
        <Status />
        <Show when={deco.view().state === "connected" || deco.view().state === "refreshing"}>
          <PauseButton />
        </Show>
      </Show>
      <RefreshButton />
      <p role="status" class="sr-only">
        {deco.announcement() || (deco.view().state === "refreshing" ? "Connected" : deco.view().word)}
      </p>
    </header>
  )
}

function Status() {
  const deco = useDeco()
  const time = () => deco.view().time
  return (
    <div class="flex items-center gap-2 text-caption" data-testid="connection-status">
      <StatusDot tone={deco.view().tone} />
      <span class="shrink-0">{deco.view().word}</span>
      <Show when={time()}>
        <span class="truncate text-muted-foreground">{deco.phone() ? `· ${time()}` : `Updated ${time()}`}</span>
      </Show>
    </div>
  )
}

function BackButton() {
  const deco = useDeco()
  const before = () => deco.trail()[deco.trail().length - 2]
  return (
    <button
      type="button"
      aria-label={before() ? `Back to ${placeLabel(before())}` : "Back"}
      onClick={deco.back}
      class="-ml-3 flex size-12 shrink-0 items-center justify-center rounded-md active:bg-accent"
    >
      <IconChevronLeft size={22} />
    </button>
  )
}

/** The router has one place for an administrator. This gives it to the TP-Link app. */
function PauseButton() {
  const deco = useDeco()
  const name = "Pause and let the TP-Link Deco app connect"
  return (
    <Button variant="outline" aria-label={name} title={name} onClick={deco.pause}>
      <IconPause size={16} />
      Pause
    </Button>
  )
}

function RefreshButton() {
  const deco = useDeco()
  const busy = () => deco.view().state === "refreshing" || deco.view().state === "connecting"
  return (
    <Button
      variant="icon"
      aria-label="Refresh data now"
      title="Refresh data now"
      aria-disabled={busy() ? "true" : undefined}
      disabled={!busy() && !deco.canRefresh()}
      onClick={deco.refresh}
    >
      <IconRefresh class={deco.view().state === "refreshing" ? "animate-[spin_800ms_linear_infinite]" : undefined} />
    </Button>
  )
}
