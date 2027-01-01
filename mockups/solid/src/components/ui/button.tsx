import { type ComponentProps } from "@solidjs/web"
import * as ButtonPrimitive from "@ui-sdk/solid/button"
import { cva, type VariantProps } from "class-variance-authority"
import { merge, omit } from "solid-js"

import { cn } from "~/lib/utils"
// Looks and sizes: docs/specifications/ui/04-components.md, C-20.
const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-2 rounded-md border border-transparent text-body font-medium whitespace-nowrap transition-colors duration-120 ease-out select-none disabled:pointer-events-none disabled:opacity-50 aria-disabled:opacity-60 data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default:
          "min-h-9 bg-primary px-3.5 text-primary-foreground hover:bg-primary-hover active:bg-primary-hover phone:min-h-12 pointer-coarse:min-h-12",
        outline:
          "min-h-9 border-input bg-background px-3.5 text-foreground hover:bg-accent active:bg-accent phone:min-h-12 pointer-coarse:min-h-12",
        text: "min-h-6 border-0 text-brand-text underline-offset-3 hover:underline phone:min-h-12 pointer-coarse:min-h-12",
        /* A text button that stands back, such as Log, About Deco and Back. */
        quiet:
          "min-h-7 gap-1.5 border-0 text-muted-foreground hover:text-foreground phone:min-h-12 pointer-coarse:min-h-12",
        icon: "size-8.5 text-muted-foreground hover:bg-accent hover:text-foreground active:bg-accent pointer-coarse:size-12",
        /* Opens a menu and says what is chosen in it. */
        pill: "min-h-8 gap-1.5 rounded-[7px] border-border px-2.5 text-muted-foreground hover:border-input hover:text-foreground data-open:border-input data-open:text-foreground data-chosen:border-transparent data-chosen:bg-info-surface data-chosen:text-brand-text phone:min-h-9 phone:hit pointer-coarse:min-h-9 pointer-coarse:hit",
        /* An item of the menu or of the list of sections. */
        item: "justify-start rounded-[7px] px-[11px] py-1.5 text-muted-foreground hover:text-foreground current:bg-info-surface current:text-brand-text"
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
