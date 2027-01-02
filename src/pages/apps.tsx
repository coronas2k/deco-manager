import { For, Show } from "solid-js"
import { ChangeNotes, ChangePill, ChangeRow, ChangeSwitch, useChange } from "~/components/change"
import { BackButton } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { spotLabel, withPriority } from "~/lib/changes"
import { useDeco } from "~/state"

const SPOT = "apps"

/** DPI / AI-QoS: which kinds of apps come first. Nobody has seen how it is switched on, so that is not offered. */
export function Apps() {
  const deco = useDeco()
  const { settings } = deco
  const change = useChange(() => SPOT)
  const now = () => (deco.past() ? null : (settings.state()?.app_qos ?? null))
  const modes = () => now()?.modes ?? []
  const priorities = () => [...new Set(modes().map((it) => it.priority))].sort((a, b) => Number(a) - Number(b))
  const send = (next: { selected: boolean; priority: string }[]) =>
    void settings.apply(
      SPOT,
      { kind: "app_qos_modes", modes: next.map(({ selected, priority }) => ({ selected, priority })) },
      now()?.seen ?? "",
    )
  return (
    <div class="page max-w-160">
      <BackButton />
      <h1 tabindex="-1">{spotLabel(SPOT)}</h1>
      <p class="muted mt-1 mb-4">{deco.snapshot().dpi_qos || "Not reported"}</p>
      <dl>
        <For each={modes()} keyed={false}>
          {(mode, index) => (
            // The notes are below, once for all of them.
            <ChangeRow
              spot={`${SPOT}-${index}`}
              label={mode().name}
              control={
                <span class="flex items-center gap-3">
                  <ChangePill
                    spot={SPOT}
                    title={`Priority of ${mode().name}`}
                    options={priorities().map((it) => [it, `Priority ${it}`])}
                    chosen={mode().priority}
                    onPick={(priority) => send(withPriority(modes(), index, priority))}
                  />
                  <ChangeSwitch
                    spot={SPOT}
                    label={mode().name}
                    on={mode().selected}
                    onPress={() => send(modes().map((it, at) => (at === index ? { ...it, selected: !it.selected } : it)))}
                  />
                </span>
              }
            />
          )}
        </For>
      </dl>
      <p role="status" class="muted mt-3">
        {change.underway() || (change.confirmed() ? "Confirmed by the Deco" : "")}
      </p>
      <ChangeNotes spot={SPOT} label={spotLabel(SPOT)} reason={now() ? change.other() : ""} />
      <Show when={now()?.on}>
        <div class="mt-4 grid justify-items-start gap-2">
          <p class="muted">
            Turning it off also ends the limits of “QoS bandwidth”. Only the TP-Link Deco app can turn it on again.
          </p>
          <Button
            variant="outline"
            aria-disabled={change.blocked() ? "true" : undefined}
            onClick={() => void settings.apply(SPOT, { kind: "app_qos_disable" }, now()?.seen ?? "")}
          >
            Turn off DPI / AI-QoS
          </Button>
        </div>
      </Show>
    </div>
  )
}
