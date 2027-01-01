import { createEffect, createSignal, Show } from "solid-js"
import { IconCheck, IconCopy } from "~/old/components/icons"
import { Button } from "~/old/components/ui/button"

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

export function CopyButton(props: { text: string; label: string; source: () => HTMLElement }) {
  const { result, copy } = createCopy(
    () => props.text,
    () => props.source(),
  )
  return (
    <>
      <span role="status" class={result() === "failed" ? "shrink-0 text-destructive" : "sr-only"}>
        {result() === "copied" ? "Copied" : result() === "failed" ? "Could not copy" : ""}
      </span>
      <Button
        variant="icon"
        aria-label={`Copy ${props.label}`}
        title="Copy"
        class="-my-0.75 -mr-1.5 size-7 pointer-coarse:-my-3 pointer-coarse:-mr-4"
        onClick={() => void copy()}
      >
        <Show when={result() === "copied"} fallback={<IconCopy size={16} />}>
          <IconCheck size={16} />
        </Show>
      </Button>
    </>
  )
}
