import { type ComponentProps, type JSX } from "@solidjs/web"
import * as TogglePrimitive from "@ui-sdk/solid/toggle"
import type { VariantProps } from "class-variance-authority"
import { createContext, merge, omit, useContext } from "solid-js"

import { cn } from "~/lib/utils"
import { toggleVariants } from "~/components/ui/toggle"
type ToggleGroupContextValue = VariantProps<typeof toggleVariants> & {
  spacing?: number | undefined
  orientation?: "horizontal" | "vertical" | undefined
}
const ToggleGroupContext = createContext<ToggleGroupContextValue>({
  size: "default",
  variant: "default",
  spacing: 0,
  orientation: "horizontal"
})
type ToggleGroupProps = (Omit<
  ComponentProps<typeof TogglePrimitive.ToggleGroup>,
  "class" | "children"
> & {
  children?: JSX.Element
  class?: string
}) &
  VariantProps<typeof toggleVariants> & {
    spacing?: number
    orientation?: "horizontal" | "vertical"
  }
const ToggleGroup = (rawProps: ToggleGroupProps) => {
  const local = merge(
    {
      spacing: 0,
      orientation: "horizontal"
    } as const,
    rawProps
  ) as ToggleGroupProps
  const others = omit(
    rawProps,
    "class",
    "children",
    "variant",
    "size",
    "spacing",
    "orientation"
  )
  return (
    <TogglePrimitive.ToggleGroup
      class={cn(
        "flex w-fit flex-row flex-wrap items-center gap-[--spacing(var(--gap))]",
        local.class
      )}
      data-orientation={local.orientation}
      data-size={local.size}

      data-spacing={local.spacing}
      data-variant={local.variant}
      orientation={local.orientation ?? "horizontal"}
      style={{ "--gap": local.spacing } as JSX.CSSProperties}
      {...others}
    >
      <ToggleGroupContext value={local}>{local.children}</ToggleGroupContext>
    </TogglePrimitive.ToggleGroup>
  )
}
type ToggleGroupItemComponentProps = (Omit<
  ComponentProps<typeof TogglePrimitive.Toggle> & {
    value: string
  },
  "class"
> & {
  class?: string
}) &
  VariantProps<typeof toggleVariants>
const ToggleGroupItem = (rawProps: ToggleGroupItemComponentProps) => {
  const local = merge(
    { variant: "default" as const, size: "default" as const },
    rawProps
  ) as ToggleGroupItemComponentProps
  const others = omit(rawProps, "class", "children", "variant", "size")
  const context = useContext(ToggleGroupContext)
  return (
    <TogglePrimitive.Toggle
      class={cn(
        toggleVariants({
          variant: context.variant || local.variant,
          size: context.size || local.size
        }),
        local.class
      )}
      data-size={context.size || local.size}

      data-spacing={context.spacing}
      data-variant={context.variant || local.variant}
      {...others}
    >
      {local.children}
    </TogglePrimitive.Toggle>
  )
}
export { ToggleGroup, ToggleGroupItem, type ToggleGroupProps }
