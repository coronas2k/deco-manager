import { type ComponentProps } from "@solidjs/web"
import * as ButtonPrimitive from "@ui-sdk/solid/button"
import { cva, type VariantProps } from "class-variance-authority"
import { merge, omit } from "solid-js"

import { cn } from "~/lib/utils"
// Looks and sizes: docs/specifications/ui/04-components.md, C-20.
const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-2 rounded-md border border-transparent text-body font-medium whitespace-nowrap transition-colors duration-120 ease-out select-none disabled:pointer-events-none disabled:opacity-50 data-disabled:opacity-50 pointer-coarse:min-h-12 pointer-coarse:min-w-12 [&_svg]:pointer-events-none [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default: "h-8 bg-primary px-3 text-primary-foreground hover:bg-primary-hover active:bg-primary-hover",
        outline: "h-8 border-input px-3 text-foreground hover:bg-accent active:bg-accent",
        text: "min-h-6 text-brand-text underline-offset-4 hover:underline",
        icon: "size-8 text-muted-foreground hover:bg-accent active:bg-accent"
      }
    },
    defaultVariants: {
      variant: "default"
    }
  }
)
type ButtonProps = Omit<
  ComponentProps<typeof ButtonPrimitive.Button>,
  "class"
> &
  VariantProps<typeof buttonVariants> & {
    class?: string
  }

// UI SDK gives every part its own data-slot. A Button that another part
// renders, like a dialog close, keeps that part's slot, which its styles and
// behavior read.
const Button = (props: ButtonProps) => {
  const rest = omit(props, "class", "variant", "render")
  return (
    <ButtonPrimitive.Button
      data-variant={props.variant ?? "default"}
      {...rest}
      class={cn(
        buttonVariants({ variant: props.variant }),
        // A focusable disabled button keeps its pointer events for a tooltip.
        !props.focusableWhenDisabled && "data-disabled:pointer-events-none",
        props.class
      )}
      render={(part, state) => {
        const slotted = merge(part, {
          get "data-slot"() {
            return props["data-slot"] ?? part["data-slot"]
          }
        })
        return props.render ? (
          props.render(slotted, state)
        ) : (
          <button {...slotted} />
        )
      }}
    />
  )
}
export { Button, buttonVariants, type ButtonProps }
