import type { JSX } from "@solidjs/web"
import { createEffect, createSignal, merge, Show } from "solid-js"
import { type Icon, IconBack, IconCheck, IconClose, IconCopy } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { Tooltip, TooltipContent, TooltipTrigger } from "~/components/ui/tooltip"
import { useFlow } from "~/state"

/** A button with an icon only. Its name is also its tooltip. */
export function IconButton(props: { icon: Icon; label: string; busy?: boolean; class?: string; iconClass?: string; size?: number; onClick: () => void }) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={(part) => (
          <Button
            {...merge(part, {
              onClick: (event: MouseEvent) => {
                ;(part.onClick as ((event: MouseEvent) => void) | undefined)?.(event)
                if (!props.busy) props.onClick()
              },
            })}
            variant="icon"
            aria-label={props.label}
            aria-disabled={props.busy ? "true" : undefined}
            class={props.class}
          >
            <props.icon size={props.size} class={props.iconClass} />
          </Button>
        )}
      />
      <TooltipContent>{props.label}</TooltipContent>
    </Tooltip>
  )
}

/** Copies text and says so for two seconds. */
export function createCopy(text: () => string) {
  const [copied, setCopied] = createSignal(false)
  createEffect(copied, (is) => {
    if (!is) return
    const timer = setTimeout(() => setCopied(false), 2000)
    return () => clearTimeout(timer)
  })
  const copy = () => navigator.clipboard.writeText(text()).then(() => setCopied(true), () => {})
  return { copied, copy }
}

export function CopyButton(props: { text: string; label: string }) {
  const { copied, copy } = createCopy(() => props.text)
  return (
    <>
      <span role="status" class="sr-only">
        {copied() ? "Copied" : ""}
      </span>
      <IconButton icon={copied() ? IconCheck : IconCopy} size={16} class="pointer-coarse:-mr-4" label={`Copy ${props.label}`} onClick={() => void copy()} />
    </>
  )
}

export function ValueRow(props: { label: string; note?: string; children: JSX.Element }) {
  return (
    <div class="row">
      <dt>
        {props.label}
        <Show when={props.note}>
          <small>{props.note}</small>
        </Show>
      </dt>
      <dd class="value">{props.children}</dd>
    </div>
  )
}

export function PanelHeader(props: { title: string; text: string }) {
  const flow = useFlow()
  return (
    <header>
      <div>
        <h2>{props.title}</h2>
        <p>{props.text}</p>
      </div>
      <Button variant="icon" aria-label="Close" class="pointer-coarse:-mr-3.75" onClick={flow.closePanel}>
        <IconClose />
      </Button>
    </header>
  )
}

export function BackButton() {
  const flow = useFlow()
  return (
    <Button variant="quiet" class="-mt-1 mb-3.5 self-start" aria-label={flow.gated() ? "Back" : "Back to Settings"} onClick={() => flow.show(flow.ui.back)}>
      <IconBack />
      Back
    </Button>
  )
}

/** A question in place, under what it is about. It opens with the focus on the button that changes nothing. */
export function Question(props: { title?: string; text: string; cancel: string; action: string; onAction: () => void }) {
  const flow = useFlow()
  return (
    <div role="group" aria-label={props.title ?? props.text} class="question basis-full">
      <p>
        <Show when={props.title}>
          <b class="block font-semibold">{props.title}</b>
        </Show>
        {props.text}
      </p>
      <Button onClick={props.onAction}>{props.action}</Button>
      <Button variant="outline" ref={(it: HTMLButtonElement) => queueMicrotask(() => it.focus())} onClick={flow.cancelQuestion}>
        {props.cancel}
      </Button>
    </div>
  )
}
