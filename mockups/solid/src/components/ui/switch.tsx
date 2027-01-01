import type { ComponentProps, JSX } from "@solidjs/web"
import * as SwitchPrimitive from "@ui-sdk/solid/switch"
import { omit } from "solid-js"

import { cn } from "~/lib/utils"
type SwitchProps = Omit<
  ComponentProps<typeof SwitchPrimitive.Switch>,
  "class"
> & {
  class?: string
  /** The word beside the track. */
  children?: JSX.Element
}
// Looks: docs/specifications/ui/04-components.md, C-23. The word belongs to the
// switch, so that a press on it works too.
const Switch = (props: SwitchProps) => {
  const rest = omit(props, "class", "children")
  return (
    <SwitchPrimitive.Switch
      {...rest}
      class={cn(
        "group/switch inline-flex shrink-0 items-center gap-2.5 rounded-md select-none data-disabled:cursor-default pointer-coarse:-my-2.25 pointer-coarse:min-h-12",
        props.class
      )}
    >
      <span class="relative h-6 w-10 rounded-full border-[1.5px] border-input transition-colors duration-180 group-aria-busy/switch:opacity-50 group-aria-checked/switch:border-primary group-aria-checked/switch:bg-primary">
        <SwitchPrimitive.SwitchThumb class="absolute top-[3.5px] left-1 size-3.5 rounded-full bg-input transition-[translate,background-color] duration-200 ease-out group-aria-checked/switch:translate-x-[15px] group-aria-checked/switch:bg-primary-foreground forced-colors:bg-[CanvasText]!" />
      </span>
      <span aria-hidden="true" class="min-w-6 text-left font-medium phone:text-right">
        {props.children}
      </span>
    </SwitchPrimitive.Switch>
  )
}
export { Switch, type SwitchProps }
