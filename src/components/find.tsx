import { createMemo, createSignal, For, Show } from "solid-js"
import { IconClose } from "~/components/icons"
import { openChange } from "~/components/change"
import { Button } from "~/components/ui/button"
import { Command, CommandDialog, CommandEmpty, CommandInput, CommandItem, CommandList } from "~/components/ui/command"
import { DialogClose } from "~/components/ui/dialog"
import { find, type Target } from "~/lib/find"
import { useDeco } from "~/state"

/** Searches the last reading. Sends nothing, and keeps nothing that was typed. C-25. */
export function Find() {
  const deco = useDeco()
  return (
    <CommandDialog title="Find anything" description="Searches the last reading" open={deco.findOpen()} onOpenChange={deco.setFindOpen}>
      <Search />
    </CommandDialog>
  )
}

function Search() {
  const deco = useDeco()
  const [query, setQuery] = createSignal("")
  const found = createMemo(() => find(deco.snapshot(), query(), openChange(deco.settings)?.setting ?? undefined))
  const open = (target: Target) => {
    if (target.kind === "setting") return deco.settingsPage.goTo(target.section, target.row)
    if (target.kind !== "list") return deco.reveal(target)
    // Back from a list leads to its row.
    deco.settingsPage.goTo(target.section, target.list)
    deco.openSub({ kind: "list", list: target.list }, `list-${target.list}`)
  }
  return (
    <Command
      filter={false}
      query={query()}
      // The library would only empty the field on the first Escape. Here Escape closes.
      onQueryChange={(text, details) => (details.reason === "escape-key" ? deco.setFindOpen(false) : setQuery(text))}
      announcement={() => (found().total === 1 ? "1 result" : `${found().total} results`)}
      onAction={(id) => {
        const hit = found().hits.find((it) => it.id === id)
        deco.setFindOpen(false)
        // After the dialog has given the focus back, so that what opens can take it.
        if (hit) setTimeout(() => open(hit.opens))
      }}
    >
      <CommandInput aria-label="Find anything" placeholder="Device, address or setting" autocomplete="off">
        <DialogClose
          render={(part) => (
            <Button {...part} variant="icon" aria-label="Close">
              <IconClose />
            </Button>
          )}
        />
      </CommandInput>
      <CommandEmpty>Nothing in the last reading matches.</CommandEmpty>
      <CommandList aria-label="Results" class="max-h-[calc(var(--app-height,100dvh)-12vh-8rem)]">
        <For each={found().hits} keyed={(hit) => hit.id}>
          {(hit) => (
            <CommandItem value={hit().id} label={hit().name}>
              <bdi class="min-w-0 font-medium wrap-anywhere">{hit().name}</bdi>
              <bdi class="min-w-0 text-right wrap-anywhere text-muted-foreground">{hit().value}</bdi>
            </CommandItem>
          )}
        </For>
      </CommandList>
      <Show when={found().total > found().hits.length}>
        <p class="muted px-4 pb-3 text-caption">and {found().total - found().hits.length} more, keep typing</p>
      </Show>
    </Command>
  )
}
