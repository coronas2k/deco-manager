import { type ComponentProps } from "@solidjs/web"
import * as TogglePrimitive from "@ui-sdk/solid/toggle"
import { cva, type VariantProps } from "class-variance-authority"
import { omit } from "solid-js"

import { cn } from "~/lib/utils"
const toggleVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-1.5 rounded-[7px] text-body font-medium whitespace-nowrap select-none disabled:opacity-50 phone:min-h-9 phone:hit pointer-coarse:min-h-9 pointer-coarse:hit",
  {
    variants: {
      variant: {
        default: "text-muted-foreground hover:bg-accent aria-pressed:bg-accent",
        outline:
          "border border-border text-muted-foreground hover:border-input hover:text-foreground aria-pressed:border-foreground aria-pressed:text-foreground"
      },
      size: {
        default: "px-2.5 py-[5px]"
      }
    },
    defaultVariants: {
      variant: "default",
      size: "default"
    }
  }
)
type ToggleProps = (Omit<
  ComponentProps<typeof TogglePrimitive.Toggle>,
  "class"
> & {
  class?: string
}) &
  VariantProps<typeof toggleVariants>
const Toggle = (props: ToggleProps) => {
  const others = omit(props, "variant", "size", "class")
  return (
    <TogglePrimitive.Toggle
      class={cn(
        toggleVariants({ variant: props.variant, size: props.size }),
        props.class
      )}

      {...others}
    />
  )
}
export { Toggle, toggleVariants, type ToggleProps }
