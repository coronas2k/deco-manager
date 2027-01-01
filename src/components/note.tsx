import { Show } from "solid-js"
import { IconLock, IconWarning } from "~/components/icons"
import { Alert, AlertDescription, AlertTitle } from "~/components/ui/alert"

/** The red note on a page without a menu. It stands in a container with `role="alert"` that is always there. */
export function Note(props: {
  /** About who is on the other side, not about something that broke. */
  lock?: boolean
  title: string
  text: string
}) {
  return (
    <Alert variant="danger" role="none" class="mt-4.5 items-start rounded-[10px] px-3.5 py-3">
      <Show when={props.lock} fallback={<IconWarning class="mt-0.5" />}>
        <IconLock class="mt-0.5" />
      </Show>
      <AlertDescription class="wrap-anywhere">
        <AlertTitle class="block">{props.title}</AlertTitle>
        {props.text}
      </AlertDescription>
    </Alert>
  )
}
