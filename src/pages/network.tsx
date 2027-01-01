import { createMemo, For, Show } from "solid-js"
import { FlowView, RateText } from "~/components/flow"
import { StatusDot } from "~/components/parts"
import { ToggleGroup, ToggleGroupItem } from "~/components/ui/toggle-group"
import { rateLabel } from "~/lib/format"
import { headline, sentence } from "~/lib/headline"
import { isAccessPoint } from "~/lib/mode"
import { mainRates } from "~/lib/overview"
import { useDeco } from "~/state"

/** The answer, the speed of the home, and the flow. */
export function Network() {
  const deco = useDeco()
  const flow = deco.network.openFlow()
  const look = () => ({ past: deco.past(), time: deco.view().time })
  const answer = createMemo(() => headline(deco.snapshot(), deco.network.home(), look()))
  const rates = () => mainRates(deco.snapshot())
  // Of an access point it may not be the speed of the home: satellites were seen to be faster.
  const named = (what: string) => (isAccessPoint(deco.snapshot()) ? `Main Deco ${what.toLowerCase()}` : what)
  return (
    <>
      <div class="summary">
        <div class="min-w-0">
          <h1 tabindex="-1">
            <StatusDot tone={answer().tone} />
            <span class="min-w-0 wrap-anywhere">{answer().text}</span>
          </h1>
          <p class="wrap-anywhere">{sentence(deco.snapshot(), deco.network.home(), look())}</p>
        </div>
        <div role="group" aria-label="Speed" title="Reading of the main Deco" class="figures">
          <dl>
            <div>
              <dt>{named("Download")}</dt>
              <dd>
                <RateText text={rateLabel(rates().down)} />
              </dd>
            </div>
            <div>
              <dt>{named("Upload")}</dt>
              <dd>
                <RateText text={rateLabel(rates().up)} />
              </dd>
            </div>
          </dl>
        </div>
      </div>
      <FlowView flow={flow()} />
      <Highlight />
    </>
  )
}

/** Dims every device on another link. At most one is chosen, and choosing it again ends that. C-26. */
function Highlight() {
  const deco = useDeco()
  const { links } = deco.network
  return (
    <Show when={links().length > 1}>
      <div class="under">
        <span class="muted" id="highlight">
          Highlight
        </span>
        <ToggleGroup
          aria-labelledby="highlight"
          variant="outline"
          spacing={1.5}
          class="phone:w-full phone:gap-y-3 max-[360px]:grid max-[360px]:grid-cols-2"
          value={[deco.network.highlight()].filter((it) => it !== null)}
          onValueChange={(value) => void deco.network.setHighlight(value[0] ?? null)}
        >
          <For each={links()} keyed={(it) => it.label}>
            {(link) => (
              <ToggleGroupItem value={link().label} class="phone:grow phone:px-1.5">
                {link().label}
                <small class="text-caption text-muted-foreground">{link().count}</small>
              </ToggleGroupItem>
            )}
          </For>
        </ToggleGroup>
      </div>
    </Show>
  )
}
