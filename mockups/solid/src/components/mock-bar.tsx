import { For, Show } from "solid-js"
import { NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "~/components/ui/native-select"
import { MAYBE_EMPTY, type Look, type State, STATES, useFlow } from "~/state"

const THEMES: [Look, string][] = [["light", "Light"], ["dark", "Dark"]]

/** Belongs to the mockup, not to the design: chooses which state of the app to look at. */
export function MockBar() {
  const flow = useFlow()
  return (
    <div class="mock-bar" role="group" aria-label="Mockup">
      <span class="phone:hidden">Mockup</span>
      <NativeSelect size="sm" aria-label="Choose a state" value={flow.ui.state} onChange={(event) => flow.pick(event.currentTarget.value as State)}>
        <For each={STATES}>
          {([group, states]) => (
            <NativeSelectOptGroup label={group}>
              <For each={states}>
                {([state, label]) => (
                  <NativeSelectOption value={state} class="text-black">
                    {label}
                  </NativeSelectOption>
                )}
              </For>
            </NativeSelectOptGroup>
          )}
        </For>
      </NativeSelect>
      <Show when={MAYBE_EMPTY.includes(flow.ui.state)}>
        <button type="button" aria-pressed={flow.ui.reading ? "true" : "false"} onClick={() => flow.showReading(true)}>
          With the last reading
        </button>
        <button type="button" aria-pressed={flow.ui.reading ? "false" : "true"} onClick={() => flow.showReading(false)}>
          Nothing read yet
        </button>
      </Show>
      <span class="flex-1" />
      <For each={THEMES}>
        {([look, label]) => (
          <button
            type="button"
            aria-pressed={flow.theme() === look ? "true" : "false"}
            onClick={() =>
              flow.setUi((d) => {
                d.look = look
              })
            }
          >
            {label}
          </button>
        )}
      </For>
    </div>
  )
}
