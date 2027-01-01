import { ChevronDownIcon } from "@lucide/solid"
import { type ComponentProps } from "@solidjs/web"
import { merge, omit } from "solid-js"

import { cn } from "~/lib/utils"

type NativeSelectProps = Omit<ComponentProps<"select">, "size"> & {
  size?: "sm" | "default"
}

const NativeSelect = (rawProps: NativeSelectProps) => {
  const local = merge({ size: "default" as const }, rawProps)
  const others = omit(rawProps, "class", "size")
  return (
    <div
      class={cn(
        "group/native-select relative w-fit has-[select:disabled]:opacity-50",
        local.class
      )}
      data-size={local.size}
      data-slot="native-select-wrapper"
    >
      <select
        data-slot="native-select"
        data-size={local.size}
        class="h-11 w-full min-w-0 appearance-none rounded-md border border-input bg-background py-1 pr-8 pl-2.5 text-base text-foreground select-none pointer-coarse:h-12 data-[size=sm]:h-7 data-[size=sm]:rounded-sm data-[size=sm]:border-white/30 data-[size=sm]:bg-white/10 data-[size=sm]:py-0 data-[size=sm]:text-[13px] data-[size=sm]:text-white pointer-coarse:data-[size=sm]:h-7"
        {...others}
      />
      <ChevronDownIcon
        class="top-1/2 right-2.5 size-4 -translate-y-1/2 text-muted-foreground pointer-events-none absolute select-none"
        data-slot="native-select-icon"
      />
    </div>
  )
}

const NativeSelectOption = (props: ComponentProps<"option">) => (
  <option data-slot="native-select-option" {...props} />
)

const NativeSelectOptGroup = (props: ComponentProps<"optgroup">) => (
  <optgroup
    data-slot="native-select-optgroup"
    {...props}
    class={cn(props.class)}
  />
)

export {
  NativeSelect,
  NativeSelectOptGroup,
  NativeSelectOption,
  type NativeSelectProps
}
