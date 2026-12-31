import { createEffect, createSignal, Show } from "solid-js"
import { createCopy } from "~/components/copy-button"
import { EmptyLine, SectionHeading } from "~/components/parts"
import { ScrollRegion } from "~/components/scroll-region"
import { Button } from "~/components/ui/button"
import { lightReply } from "~/lib/backend"
import { useDeco } from "~/state"

/** Trial build only: the Deco's own words about its status light. It changes nothing. */
export function LightReply() {
  const deco = useDeco()
  const [reply, setReply] = createSignal<string | null>(null)
  const [failed, setFailed] = createSignal(false)
  let shown!: HTMLPreElement
  const { result, copy } = createCopy(
    () => reply() ?? "",
    () => shown,
  )
  // The answer can only be a new one when a new snapshot arrives.
  createEffect(deco.snapshot, () => {
    let current = true
    const show = (text: string | null, error: boolean) => {
      if (!current) return
      setReply(text)
      setFailed(error)
    }
    lightReply().then(
      (text) => show(text, false),
      () => show(null, true),
    )
    return () => {
      current = false
    }
  })
  return (
    <section class="min-w-0">
      <SectionHeading title="Status light trial" />
      <p class="text-[0.8125rem]/[1.125rem] text-muted-foreground">
        What the Deco answered to request 0x401A, word for word. This build only reads: it cannot change the light.
      </p>
      <Show
        when={reply() !== null}
        fallback={<EmptyLine text={failed() ? "The answer could not be shown." : "Not read yet"} />}
      >
        <ScrollRegion label="Answer about the status light" class="mt-3 max-h-80 overflow-auto rounded-md border border-border">
          <pre ref={shown} class="p-3 font-mono text-xs/4">
            {reply()}
          </pre>
        </ScrollRegion>
        <div class="mt-3 flex items-center gap-3">
          <Button variant="outline" onClick={() => void copy()}>
            Copy answer
          </Button>
          <span role="status" class={result() === "failed" ? "text-destructive" : "text-muted-foreground"}>
            {result() === "copied" ? "Copied" : result() === "failed" ? "Could not copy" : ""}
          </span>
        </div>
      </Show>
    </section>
  )
}
