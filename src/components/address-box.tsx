import { createEffect, createSignal, createUniqueId, For, onSettled, Show } from "solid-js"
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteInput,
  AutocompleteItem,
  AutocompleteList,
  AutocompleteTrigger,
} from "~/components/ui/autocomplete"
import { Button } from "~/components/ui/button"
import { Field, FieldError, FieldLabel } from "~/components/ui/field"
import { InputGroupAddon } from "~/components/ui/input-group"
import { useDeco } from "~/state"

/** The Deco address: typed, or picked from the Decos that answer on this network. C-19. */
export function AddressBox(props: { value: string; onInput: (value: string) => void; error: string; readOnly: boolean }) {
  const deco = useDeco()
  const { state, found, error, search, searchOnce, forget } = deco.discovery
  const [wanted, setWanted] = createSignal(false)
  const open = () => wanted() && !props.readOnly
  const label = createUniqueId()
  onSettled(forget)
  createEffect(open, (isOpen) => {
    if (!isOpen) return
    searchOnce()
    return deco.addMenu(() => setWanted(false))
  })

  const message = () => {
    switch (state()) {
      case "running":
        return "Looking for Decos…"
      case "failed":
        return error()
      case "done":
        return found().length === 0 ? "No Decos found on this network. Type the address instead." : ""
      default:
        return ""
    }
  }
  const spoken = () => {
    if (!open()) return ""
    return message() || (found().length === 1 ? "1 Deco found" : `${found().length} Decos found`)
  }
  return (
    <Field data-field>
      <FieldLabel for="address" id={label}>
        Deco address
      </FieldLabel>
      <Autocomplete
        value={props.value}
        onValueChange={props.onInput}
        open={open()}
        // Typing does not open it: the text is an address, not a search.
        onOpenChange={(next, details) => {
          if (!next || details.reason !== "input-change") setWanted(next)
        }}
        filter={false}
        readOnly={props.readOnly}
      >
        <AutocompleteInput
          id="address"
          placeholder="Select or type an address"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          inputmode="url"
          aria-invalid={props.error ? "true" : undefined}
          aria-describedby={props.error ? "address-error" : undefined}
        >
          <InputGroupAddon align="inline-end">
            <AutocompleteTrigger
              aria-label="Toggle suggestions"
              onClick={(event) => {
                // On a touch screen the focus would open the keyboard over the list.
                if (!matchMedia("(pointer: coarse)").matches) return
                event.preventDefault()
                setWanted(!wanted())
              }}
            />
          </InputGroupAddon>
        </AutocompleteInput>
        <AutocompleteContent class="p-0">
          {/* The status below reads the same text out. */}
          <Show when={message()}>
            <p aria-hidden="true" class={["px-3.5 py-3", state() === "failed" ? "bad-text" : "muted"]}>
              {message()}
            </p>
          </Show>
          <AutocompleteList aria-labelledby={label} class={found().length ? undefined : "hidden"}>
            <For each={found()}>
              {(it) => (
                <AutocompleteItem value={it.ip} label={it.ip} class="min-h-10 justify-between">
                  <span class="shrink-0 font-medium">{it.ip}</span>
                  <Show when={it.model}>
                    <bdi class="min-w-0 truncate text-muted-foreground">{it.model}</bdi>
                  </Show>
                </AutocompleteItem>
              )}
            </For>
          </AutocompleteList>
          <Show when={state() === "done" || state() === "failed"}>
            <Button type="button" variant="text" class="mx-3.5 mb-2" onClick={() => void search()}>
              Search again
            </Button>
          </Show>
        </AutocompleteContent>
      </Autocomplete>
      <p role="status" class="sr-only">
        {spoken()}
      </p>
      <FieldError id="address-error">{props.error}</FieldError>
    </Field>
  )
}
