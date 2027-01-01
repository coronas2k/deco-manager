import {
  AlertDialog,
  AlertDialogBackdrop,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogTitle,
} from "@ui-sdk/solid/alert-dialog"
import { createEffect } from "solid-js"
import { Button, type ButtonProps } from "~/old/components/ui/button"
import { useDeco } from "~/old/state"

/** Asks before a step that cannot be taken back. Starts on Cancel, and Back or Escape cancels. */
export function ConfirmDialog(props: {
  open: boolean
  title: string
  text: string
  confirm: string
  onClose: () => void
  onConfirm: () => void
}) {
  const deco = useDeco()
  createEffect(
    () => props.open,
    (open) => (open ? deco.addLayer(() => props.onClose()) : undefined),
  )
  const answer = (variant: "outline" | "default") => (part: object) => (
    <Button variant={variant} {...(part as ButtonProps)} class="max-[37.5rem]:w-full" />
  )
  return (
    <AlertDialog
      open={props.open}
      onOpenChange={(open, details) => {
        if (open) return
        if (details.returnValue === "confirm") props.onConfirm()
        props.onClose()
      }}
    >
      <AlertDialogBackdrop class="fixed inset-0 bg-black/50" />
      <AlertDialogContent class="fixed inset-0 m-auto h-fit max-h-[calc(100dvh-2rem)] w-[min(25rem,calc(100vw-2rem))] overflow-y-auto rounded-xl border border-border bg-popover p-6 text-popover-foreground shadow-elevation">
        <AlertDialogTitle class="text-heading font-semibold">{props.title}</AlertDialogTitle>
        <AlertDialogDescription class="mt-2 text-muted-foreground">{props.text}</AlertDialogDescription>
        <div class="mt-6 flex justify-end gap-2 max-[37.5rem]:flex-col-reverse">
          <AlertDialogClose render={answer("outline")}>Cancel</AlertDialogClose>
          <AlertDialogClose value="confirm" render={answer("default")}>
            {props.confirm}
          </AlertDialogClose>
        </div>
      </AlertDialogContent>
    </AlertDialog>
  )
}
