import { Dynamic } from "@solidjs/web"
import { Show } from "solid-js"
import type { UiClient } from "~/bindings/UiClient"
import { clientIcon, IconDown, IconUp } from "~/components/icons"
import { NoRate, RouterText } from "~/components/parts"
import { clientKey } from "~/lib/overview"
import { connLabel, rateLabel } from "~/lib/format"

/** One online client on Overview. Opens the client. */
export function ClientRow(props: { client: UiClient; unitName: string; onOpen: () => void }) {
  const link = () => [connLabel(props.client.interface), props.unitName].filter(Boolean).join(" · ")
  return (
    <li class="border-b border-border last:border-b-0">
      <button
        type="button"
        data-opener={clientKey(props.client)}
        onClick={() => props.onOpen()}
        class="flex min-h-13 w-full items-center gap-3 text-left hover:bg-accent focus-visible:-outline-offset-2 active:bg-accent"
      >
        <Dynamic component={clientIcon(props.client.kind)} class="text-muted-foreground" />
        <span class="min-w-0 flex-1">
          <RouterText text={props.client.name || "Unknown device"} class="font-medium" />
          <RouterText text={link() || "Not reported"} class="text-xs text-muted-foreground" />
        </span>
        <Rates down={props.client.down_kbps} up={props.client.up_kbps} />
      </button>
    </li>
  )
}

function Rates(props: { down: number; up: number }) {
  return (
    <span class="shrink-0 text-right text-xs tabular-nums">
      <Show when={props.down !== 0 || props.up !== 0} fallback={<span class="text-muted-foreground">Idle</span>}>
        <span class="flex items-center justify-end gap-1">
          <IconDown size={12} class="text-muted-foreground" />
          <span class="sr-only">Down</span>
          {props.down < 0 ? <NoRate /> : rateLabel(props.down)}
        </span>
        <span class="flex items-center justify-end gap-1">
          <IconUp size={12} class="text-muted-foreground" />
          <span class="sr-only">Up</span>
          {props.up < 0 ? <NoRate /> : rateLabel(props.up)}
        </span>
      </Show>
    </span>
  )
}
