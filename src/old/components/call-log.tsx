import { For, Show } from "solid-js"
import { createCopy } from "~/old/components/copy-button"
import { Disclosure } from "~/old/components/disclosure"
import { IconError } from "~/old/components/icons"
import { EmptyLine } from "~/old/components/parts"
import { ScrollRegion } from "~/old/components/scroll-region"
import { Button } from "~/old/components/ui/button"
import { callSummary, callTime, logText } from "~/lib/call-log"
import { useDeco } from "~/old/state"

/** What the app asked the router, the newest call first. */
export function CallLog() {
  const deco = useDeco()
  const lines = () => [...deco.snapshot().log].reverse()
  let table!: HTMLTableElement
  const { result, copy } = createCopy(
    () => logText(lines()),
    () => table,
  )
  return (
    <Disclosure
      title="TMP call log"
      note={callSummary(deco.snapshot().log)}
      open={deco.logOpen()}
      onToggle={() => deco.setLogOpen(!deco.logOpen())}
    >
      <Show when={lines().length > 0} fallback={<EmptyLine text="No TMP calls recorded yet." />}>
        <ScrollRegion label="TMP call log" class="max-h-80 overflow-auto overscroll-contain rounded-md border border-border">
          <table ref={table} class="w-full border-spacing-0 text-left font-mono text-caption">
            <thead class="sr-only">
              <tr>
                <th scope="col">Time</th>
                <th scope="col">Endpoint</th>
                <th scope="col">Note</th>
                <th scope="col">Result</th>
              </tr>
            </thead>
            <tbody>
              <For each={lines()} keyed={false}>
                {(line) => (
                  <tr class="align-top [&>td]:px-3 [&>td]:py-1.5 max-[37.5rem]:[&>td]:px-1.5">
                    <td class="whitespace-nowrap text-muted-foreground">{callTime(line().when)}</td>
                    <td class="wrap-break-word">
                      <For each={line().endpoint.split(/(?<=_)/)}>
                        {(part) => (
                          <>
                            {part}
                            <wbr />
                          </>
                        )}
                      </For>
                    </td>
                    <td class="wrap-anywhere text-muted-foreground">{line().note}</td>
                    <td class="text-right whitespace-nowrap">
                      <Show when={!line().ok} fallback={<span class="text-muted-foreground">ok</span>}>
                        <span class="inline-flex items-center gap-1 text-destructive">
                          <IconError size={12} />
                          error
                        </span>
                      </Show>
                    </td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </ScrollRegion>
        <div class="mt-3 flex items-center gap-3">
          <Button variant="outline" onClick={() => void copy()}>
            Copy log
          </Button>
          <span role="status" class={result() === "failed" ? "text-destructive" : "text-muted-foreground"}>
            {result() === "copied" ? "Copied" : result() === "failed" ? "Could not copy" : ""}
          </span>
        </div>
      </Show>
    </Disclosure>
  )
}
