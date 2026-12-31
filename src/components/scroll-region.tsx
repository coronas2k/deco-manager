import type { JSX } from "@solidjs/web"
import { createSignal, onSettled } from "solid-js"
import { cn } from "~/lib/utils"

/** True while there is something to scroll. A region that scrolls must take the focus, or no key can move it. */
export function createOverflow(region: () => HTMLElement, inner: () => HTMLElement) {
  const [scrolls, setScrolls] = createSignal(false)
  onSettled(() => {
    const check = () => {
      const it = region()
      setScrolls(it.scrollWidth > it.clientWidth || it.scrollHeight > it.clientHeight)
    }
    const observer = new ResizeObserver(check)
    observer.observe(region())
    observer.observe(inner())
    return () => observer.disconnect()
  })
  return scrolls
}

/** Can be reached and scrolled with the keyboard, but only while there is something to scroll. */
export function ScrollRegion(props: {
  label: string
  class?: string
  ref?: (region: HTMLElement) => void
  children: JSX.Element
}) {
  let region!: HTMLDivElement
  let inner!: HTMLDivElement
  const scrolls = createOverflow(
    () => region,
    () => inner,
  )
  return (
    <div
      ref={(it) => {
        region = it
        props.ref?.(it)
      }}
      role="region"
      aria-label={props.label}
      tabindex={scrolls() ? 0 : undefined}
      class={cn("focus-visible:-outline-offset-2", props.class)}
    >
      <div ref={inner} class="w-fit min-w-full">
        {props.children}
      </div>
    </div>
  )
}
