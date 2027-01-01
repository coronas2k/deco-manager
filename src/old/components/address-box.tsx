import { createEffect, createSignal, createUniqueId, For, onSettled, Show } from "solid-js"
import { Field, FIELD } from "~/old/components/fields"
import { IconChevronDown } from "~/old/components/icons"
import { Button } from "~/old/components/ui/button"
import { cn } from "~/lib/utils"
import { useDeco } from "~/old/state"

const NOTHING_FOUND = "No Decos found on this network. Type the address instead."

/** The Deco address: typed, or picked from the Decos that answer on this network. */
export function AddressBox(props: {
  label: string
  value: string
  onInput: (value: string) => void
  error: string
  readOnly: boolean
  ref: (input: HTMLInputElement) => void
}) {
  const deco = useDeco()
  const { state, found, error, search, searchOnce } = deco.discovery
  const id = createUniqueId()
  const [wanted, setWanted] = createSignal(false)
  const open = () => wanted() && !props.readOnly
  const [active, setActive] = createSignal(-1)
  let wrapper!: HTMLDivElement
  let input!: HTMLInputElement
  let popup!: HTMLDivElement

  const show = () => {
    setActive(-1)
    setWanted(true)
    searchOnce()
  }
  const close = () => setWanted(false)
  const pick = (index: number) => {
    props.onInput(found()[index].ip)
    close()
  }
  /** On a touch screen the focus would open the keyboard over the list. */
  const focusInput = () => {
    if (!matchMedia("(pointer: coarse)").matches) input.focus()
  }

  createEffect(open, (isOpen) => {
    if (!isOpen) return
    const removeLayer = deco.addLayer(close)
    const onPointerDown = (event: PointerEvent) => {
      if (!wrapper.contains(event.target as Node)) close()
    }
    document.addEventListener("pointerdown", onPointerDown)
    return () => {
      removeLayer()
      document.removeEventListener("pointerdown", onPointerDown)
    }
  })
  createEffect(
    () => [open(), state(), found().length, active()] as const,
    ([isOpen, , , row]) => {
      if (!isOpen) return
      ;(row < 0 ? popup : popup.querySelectorAll("[role=option]")[row])?.scrollIntoView({ block: "nearest" })
    },
  )
  onSettled(() => {
    const onFocusOut = (event: FocusEvent) => {
      if (event.relatedTarget && !wrapper.contains(event.relatedTarget as Node)) close()
    }
    wrapper.addEventListener("focusout", onFocusOut)
    return () => wrapper.removeEventListener("focusout", onFocusOut)
  })

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape" && open()) {
      event.preventDefault()
      event.stopPropagation()
      close()
      return input.focus()
    }
    if (event.target !== input || props.readOnly) return
    const last = found().length - 1
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault()
      if (!open()) return void (event.key === "ArrowDown" && show())
      if (last < 0) return
      setActive(event.key === "ArrowDown" ? Math.min(active() + 1, last) : Math.max(active() - 1, 0))
    } else if (event.key === "Enter" && open() && active() >= 0) {
      event.preventDefault()
      pick(active())
    }
  }

  const message = () => {
    switch (state()) {
      case "running":
        return "Looking for Decos…"
      case "failed":
        return error()
      case "done":
        return found().length === 0 ? NOTHING_FOUND : ""
      default:
        return ""
    }
  }
  const spoken = () => {
    if (!open()) return ""
    return message() || (found().length === 1 ? "1 Deco found" : `${found().length} Decos found`)
  }

  return (
    <Field label={props.label} for={id} errorId={`${id}-error`} error={props.error}>
      <div ref={wrapper} class="relative" onKeyDown={onKeyDown}>
        <input
          ref={(it) => {
            input = it
            props.ref(it)
          }}
          id={id}
          type="text"
          role="combobox"
          aria-autocomplete="none"
          aria-expanded={open() ? "true" : "false"}
          aria-controls={`${id}-list`}
          aria-activedescendant={open() && active() >= 0 ? `${id}-${active()}` : undefined}
          aria-invalid={props.error ? "true" : undefined}
          aria-describedby={props.error ? `${id}-error` : undefined}
          placeholder="Select or type an address"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          inputmode="url"
          value={props.value}
          readonly={props.readOnly}
          onInput={(event) => props.onInput(event.currentTarget.value)}
          class={cn(FIELD, "pr-10 pointer-coarse:pr-13")}
        />
        <Button
          variant="icon"
          tabindex={-1}
          aria-label="Toggle suggestions"
          title="Toggle suggestions"
          aria-expanded={open() ? "true" : "false"}
          disabled={props.readOnly}
          onClick={() => {
            if (open()) close()
            else show()
            focusInput()
          }}
          class="absolute top-0.5 right-0.5 pointer-coarse:top-0 pointer-coarse:right-0"
        >
          <IconChevronDown size={16} />
        </Button>
        <p role="status" class="sr-only">
          {spoken()}
        </p>
        <div
          ref={popup}
          hidden={!open()}
          class="absolute inset-x-0 top-full z-20 mt-1 scroll-mb-4 overflow-hidden rounded-lg border border-border bg-popover p-1 text-popover-foreground shadow-elevation"
        >
          {/* The status above reads the same text out. */}
          <Show when={message()}>
            <p
              aria-hidden="true"
              class={["px-3 py-2.5", state() === "failed" ? "text-destructive" : "text-muted-foreground"]}
            >
              {message()}
            </p>
          </Show>
          <ul
            id={`${id}-list`}
            role="listbox"
            aria-label="Decos on this network"
            class="max-h-60 overflow-y-auto overscroll-contain"
          >
            <For each={found()}>
              {(it, index) => (
                <li
                  id={`${id}-${index()}`}
                  role="option"
                  aria-selected={index() === active() ? "true" : "false"}
                  // The focus stays in the text field.
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => pick(index())}
                  class="flex min-h-10 cursor-default items-center gap-3 rounded-md px-3 select-none hover:bg-accent aria-selected:bg-accent pointer-coarse:min-h-13"
                >
                  <span class="shrink-0">{it.ip}</span>
                  <Show when={it.model}>
                    <bdi class="min-w-0 truncate text-muted-foreground">{it.model}</bdi>
                  </Show>
                </li>
              )}
            </For>
          </ul>
          <Show when={state() === "done" || state() === "failed"}>
            <Button
              variant="text"
              class="mx-3 my-1.5"
              onClick={() => {
                setActive(-1)
                void search()
                focusInput()
              }}
            >
              Search again
            </Button>
          </Show>
        </div>
      </div>
    </Field>
  )
}
