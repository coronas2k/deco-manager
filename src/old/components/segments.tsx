import { For, Show } from "solid-js"
import type { Icon } from "~/old/components/icons"

/**
 * A few choices next to each other. Looks: docs/specifications/ui/04-components.md, C-02.
 * Only for preferences of the app. Nothing here may change the router.
 */
export function Segments<T extends string>(props: {
  label: string
  /** Groups the radio buttons in the page. */
  name: string
  choices: readonly { value: T; label: string; icon?: Icon }[]
  value: T
  onChange: (value: T) => void
  vertical?: boolean
}) {
  return (
    <div
      role="radiogroup"
      aria-label={props.label}
      class={["flex gap-0.5 rounded-md bg-accent p-0.5", props.vertical && "flex-col pointer-coarse:p-0"]}
    >
      <For each={props.choices}>
        {(choice) => (
          <label
            title={choice.icon && choice.label}
            class={[
              "relative flex h-7 items-center justify-center rounded-sm text-muted-foreground has-checked:bg-segment-thumb has-checked:text-foreground has-checked:inset-ring has-checked:inset-ring-nav-marker has-focus-visible:outline-2 has-focus-visible:outline-ring pointer-coarse:h-12",
              !props.vertical && "flex-1",
              !choice.icon && "min-w-18 px-3",
            ]}
          >
            <input
              type="radio"
              name={props.name}
              aria-label={choice.label}
              checked={props.value === choice.value}
              onChange={() => props.onChange(choice.value)}
              class="absolute inset-0 m-0 size-full cursor-default appearance-none outline-none"
            />
            <Show when={choice.icon} keyed fallback={<span class="pointer-events-none whitespace-nowrap">{choice.label}</span>}>
              {(Shape) => <Shape size={16} class="pointer-events-none" />}
            </Show>
          </label>
        )}
      </For>
    </div>
  )
}
