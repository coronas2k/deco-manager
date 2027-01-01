import { createEffect, createSignal, Show } from "solid-js"
import { IconCheck, IconCopy } from "~/components/icons"
import { IconButton } from "~/components/parts"

/** Copies `text`. When the system refuses, it selects `source`, so that the user can copy it by hand. */
export function createCopy(text: () => string, source: () => HTMLElement) {
  const [result, setResult] = createSignal<"" | "copied" | "failed">("")
  createEffect(result, (it) => {
    if (it !== "copied") return
    const timer = setTimeout(() => setResult(""), 2000)
    return () => clearTimeout(timer)
  })
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text())
      setResult("copied")
    } catch {
      setResult("failed")
      getSelection()?.selectAllChildren(source())
    }
  }
  return { result, copy }
}

/** A value with a button that copies it, or only `copy`, the part of it that is an address. C-12. */
export function Copyable(props: { text: string; copy?: string; label: string; class?: string }) {
  let source!: HTMLSpanElement
  const { result, copy } = createCopy(
    () => props.copy ?? props.text,
    () => source,
  )
  return (
    <span class="flex items-center justify-end gap-2">
      <span ref={source} class={["min-w-0 select-text", props.class]}>
        {props.text}
      </span>
      <span role="status" class={result() === "failed" ? "bad-text shrink-0" : "sr-only"}>
        {result() === "copied" ? "Copied" : result() === "failed" ? "Could not copy" : ""}
      </span>
      <Show
        when={result() === "copied"}
        fallback={<IconButton icon={IconCopy} size={16} class={PLACE} label={`Copy ${props.label}`} onClick={() => void copy()} />}
      >
        <IconButton icon={IconCheck} size={16} class={PLACE} label={`Copy ${props.label}`} onClick={() => void copy()} />
      </Show>
    </span>
  )
}

/** The icon stands on the edge of the row, and the button does not make the row higher. */
const PLACE = "-my-2 -mr-[9px] pointer-coarse:-my-3.5 pointer-coarse:-mr-[16px]"
