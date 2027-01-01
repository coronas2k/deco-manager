import { Show } from "solid-js"
import { SectionHeading } from "~/old/components/parts"
import { isAccessPoint } from "~/lib/mode"
import { useDeco } from "~/old/state"

/** Names what a Deco in access point mode leaves to the router in front of it. */
export function MainRouter(props: { does: string }) {
  const snap = useDeco().snapshot
  return (
    <Show when={isAccessPoint(snap())}>
      <section class="min-w-0">
        <SectionHeading title="Done by your main router" />
        <p class="max-w-prose py-3 text-muted-foreground">
          {props.does}. This Deco works as an access point, so these are set in the router it is connected to.
        </p>
      </section>
    </Show>
  )
}
