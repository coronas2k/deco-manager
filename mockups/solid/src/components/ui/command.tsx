import { SearchIcon } from "@lucide/solid"
import type { ComponentProps, JSX } from "@solidjs/web"
import * as CommandPrimitive from "@ui-sdk/solid/command"
import { omit } from "solid-js"

import { cn } from "~/lib/utils"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle
} from "~/components/ui/dialog"
const Command = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.Command>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.Command
    {...props}
    class={cn(
      "flex size-full flex-col overflow-hidden bg-background text-foreground",
      props.class
    )}
  />
)
const CommandInput = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandInput>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <div
    data-ui="command-input-wrapper"
    class="flex h-13 items-center gap-2.5 border-b border-border pr-2 pl-4"
  >
    <SearchIcon class="size-4.5 shrink-0" />
    <CommandPrimitive.CommandInput
      data-ui="input-group-control"
      {...omit(props, "class", "children")}
      class={cn(
        "h-full w-full min-w-0 bg-transparent text-base outline-none placeholder:text-muted-foreground focus-visible:outline-none",
        props.class
      )}
    />
    {props.children}
  </div>
)
const CommandList = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandList>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.CommandList
    {...props}
    class={cn("max-h-[60vh] scroll-py-1 overflow-x-hidden overflow-y-auto p-1.5 outline-none", props.class)}
  />
)
const CommandEmpty = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandEmpty>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.CommandEmpty
    {...props}
    class={cn("px-4 py-3 text-body text-muted-foreground empty:hidden", props.class)}
  />
)
const CommandGroup = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandGroup>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.CommandGroup
    {...props}
    class={cn("overflow-hidden p-1 text-foreground [&_*]:data-[slot=command-group-label]:px-2 [&_*]:data-[slot=command-group-label]:py-1.5 [&_*]:data-[slot=command-group-label]:text-xs [&_*]:data-[slot=command-group-label]:font-medium [&_*]:data-[slot=command-group-label]:text-muted-foreground", props.class)}
  />
)
const CommandGroupLabel = CommandPrimitive.CommandGroupLabel
const CommandSeparator = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandSeparator>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.CommandSeparator
    {...props}
    class={cn("-mx-1 h-px bg-border", props.class)}
  />
)
const CommandShortcut = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandShortcut>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.CommandShortcut
    {...props}
    class={cn("ml-auto text-xs tracking-widest text-muted-foreground group-data-highlighted/command-item:text-foreground", props.class)}
  />
)
const CommandItem = (
  props: Omit<
    ComponentProps<typeof CommandPrimitive.CommandItem>,
    "class" | "children"
  > & {
    class?: string
    children?: JSX.Element
  }
) => (
  <CommandPrimitive.CommandItem
    {...props}
    class={cn(
      "flex cursor-pointer items-center justify-between gap-4 rounded-[7px] px-2.5 py-2 text-body outline-none select-none data-highlighted:bg-accent pointer-coarse:min-h-12",
      props.class
    )}
  />
)
const CommandItemLabel = CommandPrimitive.CommandItemText
const CommandItemDescription = (props: ComponentProps<"span">) => (
  <span {...props} />
)
type CommandDialogProps = ComponentProps<typeof Dialog> & {
  class?: string
  title?: string
  description?: string
  showCloseButton?: boolean
}
const CommandDialog = (props: CommandDialogProps) => {
  const rest = omit(
    props,
    "class",
    "title",
    "description",
    "showCloseButton",
    "children"
  )
  return (
    <Dialog {...rest}>
      <DialogContent
        class={cn(
          "top-[12vh] block w-[calc(100%-2rem)] max-w-140 translate-y-0 gap-0 overflow-hidden rounded-[12px] border border-border bg-background p-0 shadow-elevation ring-0 sm:max-w-140",
          props.class
        )}
        showCloseButton={props.showCloseButton ?? false}
      >
        <DialogHeader class="sr-only">
          <DialogTitle>{props.title ?? "Command Palette"}</DialogTitle>
          <DialogDescription>
            {props.description ?? "Search for a command to run..."}
          </DialogDescription>
        </DialogHeader>
        {props.children}
      </DialogContent>
    </Dialog>
  )
}
export {
  Command,
  CommandInput,
  CommandList,
  CommandEmpty,
  CommandGroup,
  CommandGroupLabel,
  CommandSeparator,
  CommandShortcut,
  CommandItem,
  CommandItemLabel,
  CommandItemDescription,
  CommandDialog
}
