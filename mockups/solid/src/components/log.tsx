import { For, Show } from "solid-js"
import { IconWarning } from "~/components/icons"
import { createCopy } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { asText } from "~/lib/format"
import { useFlow } from "~/state"

/** What Deco asked the router, newest first, in a box that never gets higher than the window. */
export function Log() {
  const flow = useFlow()
  const { copied, copy } = createCopy(() => asText(flow.calls()))
  const failed = () => flow.calls().filter((it) => !it.ok).length
  const count = () => (failed() ? `${flow.calls().length - failed()} ok, ${failed()} failed` : `${flow.calls().length} calls`)
  return (
    <Show when={flow.calls().length} fallback={<p class="muted">No calls recorded yet.</p>}>
      <div class="log-intro">
        <p class="muted">What Deco asked your router, newest first. {count()}.</p>
        <Button variant="outline" onClick={() => void copy()}>
          {copied() ? "Copied" : "Copy log"}
        </Button>
      </div>
      <div class="log-box" role="region" aria-label="Log" tabindex="0">
        <ol>
          <For each={flow.calls()}>
            {(it) => (
              <li data-failed={it.ok ? undefined : ""}>
                <span class="muted">{it.time}</span>
                <span>
                  {/* A name may break after each underscore. */}
                  <For each={it.name.split("_")}>
                    {(part, i) => (
                      <Show when={i() > 0} fallback={part}>
                        _<wbr />
                        {part}
                      </Show>
                    )}
                  </For>{" "}
                  <span class="muted">{it.opcode}</span>
                </span>
                <Show when={!it.ok} fallback={<span class="muted">ok</span>}>
                  <span class="bad-text inline-flex items-center gap-1.25">
                    <IconWarning size={14} />
                    error
                  </span>
                </Show>
                <span class="muted note">{it.note}</span>
              </li>
            )}
          </For>
        </ol>
      </div>
    </Show>
  )
}
