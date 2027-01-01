import type { ComponentProps } from "@solidjs/web"
import * as RadioPrimitive from "@ui-sdk/solid/radio"

import { cn } from "~/lib/utils"
type RadioGroupProps = Omit<
  ComponentProps<typeof RadioPrimitive.RadioGroup>,
  "class"
> & {
  class?: string
}
// Segments with words instead of circles: docs/specifications/ui/04-components.md, C-02.
const RadioGroup = (props: RadioGroupProps) => (
  <RadioPrimitive.RadioGroup
    {...props}
    class={cn("flex w-fit gap-0.5 rounded-md border border-input p-0.5 phone:-my-1.5 pointer-coarse:-my-1.5", props.class)}
  />
)
type RadioGroupItemProps = Omit<
  ComponentProps<typeof RadioPrimitive.Radio>,
  "class"
> & {
  class?: string
}
const RadioGroupItem = (props: RadioGroupItemProps) => (
  <RadioPrimitive.Radio
    {...props}
    class={cn(
      "rounded-[6px] px-[11px] py-1 font-medium text-muted-foreground hover:text-foreground aria-checked:bg-primary aria-checked:text-primary-foreground phone:min-h-9 phone:hit pointer-coarse:min-h-9 pointer-coarse:hit",
      props.class
    )}
  />
)
export {
  RadioGroup,
  RadioGroupItem,
  type RadioGroupItemProps,
  type RadioGroupProps
}
