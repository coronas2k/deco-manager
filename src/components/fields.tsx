import type { JSX } from "@solidjs/web"
import { createEffect, createSignal, createUniqueId, For, Show } from "solid-js"
import { IconClear, IconEye, IconEyeOff, IconSearch, IconSortAscending, IconSortDescending } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { cn } from "~/lib/utils"

// Looks and sizes: docs/specifications/ui/04-components.md, C-16 and C-19.
// On a touch screen the text has 16px, because iOS zooms the page for anything smaller.
export const FIELD =
  "h-9 w-full min-w-0 rounded-md border border-input bg-background px-3 text-foreground placeholder:text-muted-foreground read-only:text-muted-foreground aria-invalid:border-destructive pointer-coarse:h-12 pointer-coarse:text-base"

/** A label, its control and what is wrong with it. */
export function Field(props: { label: string; for: string; errorId: string; error: string; children: JSX.Element }) {
  return (
    <div data-field class="scroll-mb-4 scroll-mt-2">
      <label for={props.for} class="mb-1 block font-medium">
        {props.label}
      </label>
      {props.children}
      <Show when={props.error}>
        <p id={props.errorId} class="mt-1 text-[0.8125rem]/[1.125rem] text-destructive">
          {props.error}
        </p>
      </Show>
    </div>
  )
}

type TextFieldProps = {
  label: string
  value: string
  onInput: (value: string) => void
  error: string
  readOnly: boolean
  ref?: (input: HTMLInputElement) => void
}

export function EmailField(props: TextFieldProps & { autocomplete?: "username" | "email" }) {
  const id = createUniqueId()
  return (
    <Field label={props.label} for={id} errorId={`${id}-error`} error={props.error}>
      <input
        ref={(it) => props.ref?.(it)}
        id={id}
        type="email"
        autocomplete={props.autocomplete ?? "username"}
        spellcheck="false"
        value={props.value}
        readonly={props.readOnly}
        aria-invalid={props.error ? "true" : undefined}
        aria-describedby={props.error ? `${id}-error` : undefined}
        onInput={(event) => props.onInput(event.currentTarget.value)}
        class={FIELD}
      />
    </Field>
  )
}

export function PasswordField(
  props: TextFieldProps & { focusFirst: boolean; autocomplete?: "off" | "current-password" | "new-password" },
) {
  const id = createUniqueId()
  const [visible, setVisible] = createSignal(false)
  // After Connect the field is empty, and the next password starts hidden again.
  createEffect(
    () => props.value === "",
    (empty) => {
      if (empty) setVisible(false)
    },
  )
  return (
    <Field label={props.label} for={id} errorId={`${id}-error`} error={props.error}>
      <div class="relative">
        <input
          ref={(it) => props.ref?.(it)}
          id={id}
          type={visible() ? "text" : "password"}
          autocomplete={props.autocomplete ?? "off"}
          autocapitalize="off"
          spellcheck="false"
          value={props.value}
          readonly={props.readOnly}
          data-focus-first={props.focusFirst ? "" : undefined}
          aria-invalid={props.error ? "true" : undefined}
          aria-describedby={props.error ? `${id}-error` : undefined}
          onInput={(event) => props.onInput(event.currentTarget.value)}
          class={cn(FIELD, "pr-10 pointer-coarse:pr-13")}
        />
        <Button
          variant="icon"
          aria-label={visible() ? "Hide password" : "Show password"}
          title={visible() ? "Hide password" : "Show password"}
          onClick={() => setVisible(!visible())}
          class="absolute top-0.5 right-0.5 pointer-coarse:top-0 pointer-coarse:right-0"
        >
          <Show when={visible()} fallback={<IconEye size={16} />}>
            <IconEyeOff size={16} />
          </Show>
        </Button>
      </div>
    </Field>
  )
}

export function SearchField(props: {
  label: string
  placeholder: string
  value: string
  onInput: (value: string) => void
}) {
  let input!: HTMLInputElement
  return (
    <div class="relative">
      <IconSearch
        size={16}
        class="pointer-events-none absolute top-2.5 left-3 text-muted-foreground pointer-coarse:top-4"
      />
      <input
        ref={input}
        type="search"
        aria-label={props.label}
        placeholder={props.placeholder}
        autocomplete="off"
        spellcheck="false"
        value={props.value}
        onInput={(event) => props.onInput(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key !== "Escape" || props.value === "") return
          event.preventDefault()
          props.onInput("")
        }}
        class={cn(
          FIELD,
          "appearance-none pl-9 text-ellipsis [&::-webkit-search-cancel-button]:hidden",
          props.value && "pr-9 pointer-coarse:pr-12",
        )}
      />
      <Show when={props.value}>
        <Button
          variant="icon"
          aria-label="Clear search"
          title="Clear search"
          onClick={() => {
            props.onInput("")
            input.focus()
          }}
          class="absolute top-1.5 right-1.5 size-6 rounded-sm pointer-coarse:top-0 pointer-coarse:right-0"
        >
          <IconClear size={16} />
        </Button>
      </Show>
    </div>
  )
}

export type Choice = { value: string; label: string }

/** Native, because it is accessible on every system. Only for what the app shows, never for the router. */
export function SelectField(props: {
  label: string
  choices: readonly Choice[]
  value: string
  onChange: (value: string) => void
  class?: string
}) {
  return (
    <select
      aria-label={props.label}
      title={props.label}
      onChange={(event) => props.onChange(event.currentTarget.value)}
      class={cn(
        "h-8 min-w-0 rounded-md border border-input bg-background px-2 text-[0.8125rem] text-foreground text-ellipsis pointer-coarse:h-12 pointer-coarse:text-base",
        props.class,
      )}
    >
      <For each={props.choices} keyed={(it) => it.value}>
        {(choice) => (
          <option value={choice().value} selected={choice().value === props.value}>
            {choice().label}
          </option>
        )}
      </For>
    </select>
  )
}

export function SortControl(props: {
  choices: readonly Choice[]
  value: string
  descending: boolean
  onChange: (value: string) => void
  onTurn: () => void
}) {
  /** Says what it is now. */
  const direction = () => (props.descending ? "Sort descending" : "Sort ascending")
  return (
    <div class="flex min-w-0 gap-1">
      <SelectField label="Sort by" choices={props.choices} value={props.value} onChange={props.onChange} />
      <Button variant="icon" aria-label={direction()} title={direction()} onClick={() => props.onTurn()}>
        <Show when={props.descending} fallback={<IconSortAscending size={16} />}>
          <IconSortDescending size={16} />
        </Show>
      </Button>
    </div>
  )
}
