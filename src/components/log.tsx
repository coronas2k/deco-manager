import { createEffect, createMemo, For, Show } from "solid-js"
import type { UiLogLine } from "~/bindings/UiLogLine"
import { createCopy } from "~/components/copy-button"
import { IconWarning } from "~/components/icons"
import { createOverflow } from "~/components/scroll-region"
import { Button } from "~/components/ui/button"
import { callCount, callName, callTime, logText, newCalls } from "~/lib/call-log"
import { useDeco } from "~/state"

/**
 * What Deco asked the router, newest first, in a box that is never higher than the page.
 * It has no heading. What holds it needs the class `log-area`.
 */
export function Log() {
  const deco = useDeco()
  return (
    <Show when={deco.snapshot().log.length > 0} fallback={<p class="muted">No calls recorded yet.</p>}>
      <Calls />
    </Show>
  )
}

function Calls() {
  const deco = useDeco()
  let box: HTMLDivElement | undefined
  let list!: HTMLOListElement
  /** The first line in sight, and how far it stands above the upper edge. */
  let reading: { index: number; above: number } | undefined
  // Runs before the new calls are on the page, so it can still see what was being read.
  const lines = createMemo<UiLogLine[]>((before) => {
    const now = [...deco.snapshot().log].reverse()
    reading = undefined
    if (box && before && box.scrollTop > 0) {
      const top = box.scrollTop
      const rows = [...list.children] as HTMLElement[]
      const index = rows.findIndex((it) => it.offsetTop + it.offsetHeight > top)
      if (index >= 0) reading = { index: index + newCalls(before, now), above: top - rows[index].offsetTop }
    }
    return now
  })
  createEffect(lines, () => {
    const row = reading && (list.children[reading.index] as HTMLElement | undefined)
    if (box && reading && row) box.scrollTop = row.offsetTop + reading.above
  })
  const scrolls = createOverflow(
    () => box!,
    () => list,
  )
  const { result, copy } = createCopy(
    () => logText(lines()),
    () => list,
  )
  return (
    <>
      <div class="log-intro">
        <p class="muted">What Deco asked your router, newest first. {callCount(lines())}.</p>
        <span role="status" class={result() === "failed" ? "bad-text ml-auto" : "sr-only"}>
          {result() === "copied" ? "Copied" : result() === "failed" ? "Could not copy" : ""}
        </span>
        <Button variant="outline" onClick={() => void copy()}>
          {result() === "copied" ? "Copied" : "Copy log"}
        </Button>
      </div>
      <div ref={(it) => (box = it)} class="log-box" role="region" aria-label="Log" tabindex={scrolls() ? 0 : undefined}>
        <ol ref={list}>
          <For each={lines()} keyed={false}>
            {(line) => <Call line={line()} />}
          </For>
        </ol>
      </div>
    </>
  )
}

function Call(props: { line: UiLogLine }) {
  const call = () => callName(props.line.endpoint)
  return (
    <li data-failed={props.line.ok ? undefined : ""}>
      <span class="muted">{callTime(props.line.when)}</span>
      <span>
        {/* A name may break after each underscore. */}
        <For each={call().name.split(/(?<=_)/)} keyed={false}>
          {(part) => (
            <>
              {part()}
              <wbr />
            </>
          )}
        </For>{" "}
        <span class="muted">{call().opcode}</span>
      </span>
      <Show when={!props.line.ok} fallback={<span class="muted">ok</span>}>
        <span class="bad-text inline-flex items-center gap-1.25 self-start">
          <IconWarning size={14} />
          error
        </span>
      </Show>
      <span class="muted note">{props.line.note}</span>
    </li>
  )
}
