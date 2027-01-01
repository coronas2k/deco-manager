import { Dynamic } from "@solidjs/web"
import type { UiClient } from "~/bindings/UiClient"
import { clientIcon } from "~/old/components/icons"
import { Rates, RouterText } from "~/old/components/parts"
import { clientKey } from "~/lib/overview"
import { connLabel } from "~/lib/format"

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
          <RouterText text={link() || "Not reported"} class="text-caption text-muted-foreground" />
        </span>
        <Rates down={props.client.down_kbps} up={props.client.up_kbps} />
      </button>
    </li>
  )
}
