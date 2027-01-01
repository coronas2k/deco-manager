import { type ComponentProps } from "@solidjs/web"
import * as TooltipPrimitive from "@ui-sdk/solid/tooltip"
import { omit } from "solid-js"

import { cn } from "~/lib/utils"
type TooltipProps = ComponentProps<typeof TooltipPrimitive.Tooltip>
const Tooltip = (props: TooltipProps) => <TooltipPrimitive.Tooltip {...props} />
type TooltipTriggerProps = Omit<
  ComponentProps<typeof TooltipPrimitive.TooltipTrigger>,
  "class"
> & {
  class?: string
}
const TooltipTrigger = (props: TooltipTriggerProps) => (
  <TooltipPrimitive.TooltipTrigger {...props} />
)
type TooltipContentProps = Omit<
  ComponentProps<typeof TooltipPrimitive.TooltipContent>,
  "class"
> & {
  class?: string
}
const TooltipContent = (props: TooltipContentProps) => {
  const others = omit(props, "class", "children")
  return (
    <>
      <TooltipPrimitive.TooltipContent
        class={cn(
          "z-50 w-fit max-w-xs rounded-md border border-border bg-popover px-3 py-1.5 text-caption text-popover-foreground shadow-elevation",
          props.class
        )}
        {...others}
      >
        {props.children}
      </TooltipPrimitive.TooltipContent>
    </>
  )
}
export { Tooltip, TooltipContent, TooltipTrigger }
