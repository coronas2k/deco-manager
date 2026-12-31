import { useDeco } from "~/state"

/** When the app tries again. A screen reader hears it once, not every second. */
export function Countdown() {
  const deco = useDeco()
  return (
    <>
      <span aria-hidden="true" class="tabular-nums">
        {deco.retryIn() ? `Trying again in ${deco.retryIn()}.` : "Trying again soon."}
      </span>
      <span class="sr-only">Trying again soon.</span>
    </>
  )
}
