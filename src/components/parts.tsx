import type { JSX } from "@solidjs/web"
import { merge, onSettled, Show } from "solid-js"
import { type Icon, IconBack, IconClose } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { Tooltip, TooltipContent, TooltipTrigger } from "~/components/ui/tooltip"
import type { Tone } from "~/lib/connection"
import { useDeco } from "~/state"

export const NOT_REPORTED = "Not reported"

/** C-03. A word always stands beside it. */
export const StatusDot = (props: { tone: Tone }) => <span aria-hidden="true" class="status-dot" data-tone={props.tone} />

/** A button with an icon only. Its name is also its tooltip, where a shortcut can follow it. */
export function IconButton(props: {
  icon: Icon
  label: string
  shortcut?: string
  busy?: boolean
  class?: string
  iconClass?: string
  size?: number
  onClick: () => void
}) {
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
      <TooltipContent>
        {props.label}
        <Show when={props.shortcut}> ({props.shortcut})</Show>
      </TooltipContent>
    </Tooltip>
  )
}

/** A label and its value. Inside a `<dl>`. C-05. */
export function ValueRow(props: { id?: string; label: string; caption?: JSX.Element; children: JSX.Element }) {
  return (
    <div class="row" data-row={props.id}>
      <dt>
        {props.label}
        <Show when={props.caption}>
          <small>{props.caption}</small>
        </Show>
      </dt>
      <dd class="value">{props.children}</dd>
    </div>
  )
}

/** The frame of every panel. C-24. Where it stands is in shell.css and in `panelOver`. */
export function Panel(props: { title: string; text: string; children: JSX.Element }) {
  const deco = useDeco()
  return (
    <aside class="panel" aria-label={props.title} data-over={deco.panelOver() ? "" : undefined}>
      <header>
        <div class="min-w-0">
          <h2 tabindex="-1" dir="auto" class="text-left wrap-anywhere">
            {props.title}
          </h2>
          <p>{props.text}</p>
        </div>
        <Button variant="icon" aria-label="Close" class="-mr-2 pointer-coarse:-mr-3.75" onClick={deco.closePanel}>
          <IconClose />
        </Button>
      </header>
      {props.children}
    </aside>
  )
}

/** C-22. First thing on a page that is not in the menu. */
export function BackButton() {
  const deco = useDeco()
  return (
    <Button
      variant="quiet"
      class="-mt-1 mb-3.5 self-start"
      aria-label={deco.stage() === "gate" ? "Back" : "Back to Settings"}
      onClick={deco.closeSub}
    >
      <IconBack />
      Back
    </Button>
  )
}

/** Asked in place, under what it is about. It opens with the focus on the button that changes nothing. C-21. */
export function Question(props: { title?: string; text: string; cancel: string; action: string; onAction: () => void }) {
  const deco = useDeco()
  let box!: HTMLDivElement
  let cancel!: HTMLButtonElement
  onSettled(() => {
    cancel.focus()
    // The focus shows only its button.
    box.scrollIntoView({ block: "nearest" })
  })
  return (
    <div ref={box} role="group" aria-label={props.title ?? props.text} class="question basis-full">
      <p>
        <Show when={props.title}>
          <b class="block font-semibold">{props.title}</b>
        </Show>
        {props.text}
      </p>
      <Button onClick={props.onAction}>{props.action}</Button>
      <Button variant="outline" ref={(it: HTMLButtonElement) => (cancel = it)} onClick={deco.cancelQuestion}>
        {props.cancel}
      </Button>
    </div>
  )
}
