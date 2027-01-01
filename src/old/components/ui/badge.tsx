import {
  dynamic,
  type JSX,
  type ComponentProps,
  type ValidComponent
} from "@solidjs/web"
import { cva, type VariantProps } from "class-variance-authority"
import { isStatic, omit } from "solid-js"

import { cn } from "~/lib/utils"

type PolymorphicProps<T extends ValidComponent, P> = Omit<
  P,
  "as" | "class" | "children"
> &
  Omit<
    ComponentProps<T>,
    keyof P | "as" | "class" | "children" | "onChange"
  > & {
    as?: T
    class?: string | undefined
    children?: JSX.Element
  }

// Looks: docs/specifications/ui/04-components.md, C-06.
const badgeVariants = cva(
  "inline-block h-5.5 max-w-60 shrink-0 truncate rounded-full border border-transparent px-2 text-caption/5 font-medium",
  {
    variants: {
      variant: {
        neutral: "bg-accent text-foreground",
        warn: "bg-warn-surface text-warn",
        idle: "border-border text-muted-foreground",
        danger: "bg-danger-surface text-destructive",
        brand: "bg-info-surface text-brand-text"
      }
    },
    defaultVariants: {
      variant: "neutral"
    }
  }
)

type BadgeProps<T extends ValidComponent = "span"> = PolymorphicProps<
  T,
  ComponentProps<"span">
> &
  VariantProps<typeof badgeVariants> &
  Pick<ComponentProps<T>, "class">

const Badge = <T extends ValidComponent = "span">(props: BadgeProps<T>) => {
  const others = omit(props as BadgeProps, "class", "as", "variant")
  const Comp = dynamic(() => props.as ?? "span", {
    static: isStatic(props, "as")
  })
  return (
    <Comp
      class={cn(badgeVariants({ variant: props.variant }), props.class)}
      data-slot="badge"
      data-variant={props.variant}
      {...others}
    />
  )
}

export { Badge, badgeVariants, type BadgeProps }
