import type { JSX } from "@solidjs/web"
import { Show } from "solid-js"
import { cn } from "~/lib/utils"

/**
 * A value with a switch for a router setting. Goes inside a `<dl>`, beside `ValueRow`.
 * Looks and rules: docs/specifications/ui/04-components.md, C-23. Only for the changes
 * that rule 1 of CLAUDE.md lists.
 */
export function SwitchRow(props: {
  label: string
  value: string
  /** What the switch turns on, for a screen reader. */
  setting: string
  /** Null when the setting cannot be changed: then there is no switch. */
  on: boolean | null
  /** The change is on its way. The switch already stands where the user put it. */
  saving?: boolean
  /** Another change waits for its result. */
  blocked?: boolean
  onChange: (on: boolean) => void
  /** What the user has to know or do. Stands below the row. */
  note?: JSX.Element
}) {
  const off = () => props.saving || props.blocked
  return (
    <div class="grid grid-cols-[fit-content(50%)_minmax(0,1fr)] border-b border-border last:border-b-0">
      <dt class="flex min-h-11 items-center py-3 font-medium pointer-coarse:min-h-13">{props.label}</dt>
      <dd class="flex min-h-11 items-center justify-end gap-3 py-3 pl-6 text-right text-muted-foreground pointer-coarse:min-h-13">
        <span class="min-w-0 wrap-anywhere">{props.saving ? "Saving…" : props.value || "Not reported"}</span>
        <Show when={props.on !== null}>
          <button
            type="button"
            role="switch"
            aria-label={props.setting}
            aria-checked={props.on ? "true" : "false"}
            // Not `disabled`: the switch keeps the focus while it saves.
            aria-disabled={off() ? "true" : undefined}
            onClick={() => {
              if (!off()) props.onChange(!props.on)
            }}
            class={cn(
              "group -my-1 flex h-7 shrink-0 items-center rounded-full pointer-coarse:-my-3.5 pointer-coarse:h-12 pointer-coarse:w-12 pointer-coarse:justify-end",
              props.blocked && "opacity-50",
            )}
          >
            <span class="flex h-5 w-9 items-center rounded-full border border-input p-0.5 transition-colors duration-120 ease-out group-aria-checked:border-primary group-aria-checked:bg-primary motion-reduce:transition-none">
              <span class="status-dot size-3.5 bg-input transition-transform duration-120 ease-out group-aria-checked:translate-x-4 group-aria-checked:bg-primary-foreground motion-reduce:transition-none" />
            </span>
          </button>
        </Show>
      </dd>
      <Show when={props.note}>
        <dd class="col-span-2">{props.note}</dd>
      </Show>
    </div>
  )
}
