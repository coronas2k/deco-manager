import type { JSX } from "@solidjs/web"
import { createEffect, createSignal } from "solid-js"
import { Button } from "~/components/ui/button"
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from "~/components/ui/dropdown-menu"
import { useDeco } from "~/state"

/** A pill that opens a menu. On a phone the menu is a sheet, which then says what it is about. C-28. */
export function PillMenu(props: {
  title: string
  label?: string
  chosen?: boolean
  align?: "start" | "end"
  class?: string
  /** Its `data-opener`, when a question can follow. */
  opener?: string
  pill: JSX.Element
  children: JSX.Element
}) {
  const deco = useDeco()
  const [open, setOpen] = createSignal(false)
  createEffect(open, (is) => (is ? deco.addMenu(() => setOpen(false)) : undefined))
  return (
    // Not "auto": that looks at the width only, and a phone on its side is wide.
    <DropdownMenu presentation={deco.phone() ? "sheet" : "popover"} open={open()} onOpenChange={(is) => setOpen(is)}>
      <DropdownMenuTrigger
        render={(part) => (
          <Button
            {...part}
            variant="pill"
            class={props.class}
            aria-label={props.label}
            data-opener={props.opener}
            data-chosen={props.chosen ? "" : undefined}
          >
            {props.pill}
          </Button>
        )}
      />
      <DropdownMenuContent align={props.align ?? "start"} sideOffset={6} class="max-w-80 min-w-44 data-[presentation=sheet]:max-w-none">
        <DropdownMenuGroup>
          <DropdownMenuLabel class="hidden in-data-[presentation=sheet]:block">{props.title}</DropdownMenuLabel>
          {props.children}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
