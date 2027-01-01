import { type ComponentProps } from "@solidjs/web"
import * as InputPrimitive from "@ui-sdk/solid/input"

import { cn } from "~/lib/utils"

type InputProps = Omit<ComponentProps<typeof InputPrimitive.Input>, "class"> & {
  class?: string
}

const Input = (props: InputProps) => (
  <InputPrimitive.Input
    {...props}
    class={cn(
      "h-10 w-full min-w-0 rounded-md border border-input bg-transparent px-3 text-body outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-50 aria-invalid:border-destructive phone:h-12 phone:text-base pointer-coarse:h-12 pointer-coarse:text-base",
      props.class
    )}
  />
)

export { Input, type InputProps }
