import { createMemo, createSignal, For } from "solid-js"
import { IconClose } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { Command, CommandDialog, CommandEmpty, CommandInput, CommandItem, CommandList } from "~/components/ui/command"
import { DialogClose } from "~/components/ui/dialog"
import { useFlow } from "~/state"

interface Hit {
  id: string
  name: string
  value: string
  open: () => void
}
const SUGGESTED = ["DNS", "Address", "5 GHz channel", "Firmware"]

/** Searches the last reading: devices, Decos and settings. Sends nothing. */
export function Find() {
  const flow = useFlow()
  const [query, setQuery] = createSignal("")
  const all = createMemo((): Hit[] => [
    ...flow.home.clients.map((it) => ({ id: it.id, name: it.name, value: `${flow.rateOf(it)}, ${it.ip}`, open: () => flow.reveal(it.id) })),
    ...flow.home.units.map((it) => ({ id: it.id, name: `${it.name} Deco`, value: `${it.model}, ${it.ip}`, open: () => flow.reveal(it.id) })),
    ...flow.shownSections().flatMap((section) =>
      section.rows.map((row, i) => {
        const value = row.key === undefined ? row.value : row.on ? "On" : "Off"
        const channel = row.label.endsWith("GHz")
        return {
          id: `${section.id}-${i}`,
          name: channel ? `${row.label} channel` : row.label,
          value: channel ? value.replace("Channel ", "") : value,
          open: () => flow.goToSection(section.id),
        }
      }),
    ),
  ])
  const hits = createMemo(() => {
    const text = query().trim().toLowerCase()
    const has = (word: string) => word.toLowerCase().includes(text)
    const found = text
      ? all().filter((it) => has(`${it.name} ${it.value}`)).sort((a, b) => Number(has(b.name)) - Number(has(a.name)))
      : SUGGESTED.flatMap((name) => all().find((it) => it.name === name) ?? [])
    return found.slice(0, 7)
  })
  const setOpen = (open: boolean) => {
    flow.setUi((d) => {
      d.find = open
    })
    if (!open) setQuery("")
  }
  return (
    <CommandDialog title="Find anything" description="Searches the last reading" open={flow.ui.find} onOpenChange={setOpen}>
      <Command
        filter={false}
        query={query()}
        // The library would only empty the field on the first Escape. Here Escape closes.
        onQueryChange={(text, details) => (details.reason === "escape-key" ? setOpen(false) : setQuery(text))}
        onAction={(id) => {
          const hit = hits().find((it) => it.id === id)
          setOpen(false)
          // After the dialog has given the focus back, so that what opens can take it.
          if (hit) setTimeout(hit.open)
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
        <CommandList aria-label="Results">
          <For each={hits()} keyed={(hit) => hit.id}>
            {(hit) => (
              <CommandItem value={hit().id} label={hit().name}>
                <b class="font-medium">{hit().name}</b>
                <span class="text-right text-muted-foreground">{hit().value}</span>
              </CommandItem>
            )}
          </For>
        </CommandList>
      </Command>
    </CommandDialog>
  )
}
