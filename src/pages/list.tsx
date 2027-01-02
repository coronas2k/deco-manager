import { createMemo, For, Show } from "solid-js"
import { BackButton } from "~/components/parts"
import { createListEdit, ListActions, ListEditor } from "~/components/list-edit"
import { ScrollRegion } from "~/components/scroll-region"
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from "~/components/ui/table"
import { type ListId, listPage } from "~/lib/settings-rows"
import { cn } from "~/lib/utils"
import { useDeco } from "~/state"

/** All entries of one list of Settings. In a narrow window only the table scrolls sideways. C-17. */
export function ListPage(props: { id: ListId }) {
  const deco = useDeco()
  const list = createMemo(() => listPage(props.id, deco.snapshot()))
  const edit = createListEdit(() => props.id)
  const actions = () => list().rows.map((_, index) => edit.actions(index))
  const hasActions = () => actions().some((it) => it.length > 0)
  return (
    <div class="page max-w-270">
      <BackButton />
      <h1 tabindex="-1">{list().title}</h1>
      <p class="muted mt-1">{list().count}</p>
      <ListEditor edit={edit} title={list().title} />
      <Show when={list().rows.length > 0}>
        <ScrollRegion label={list().title} class="mt-4 overflow-x-auto overscroll-x-contain">
          <Table class="entries">
            <TableCaption class="sr-only">{list().title}</TableCaption>
            <TableHeader>
              <TableRow>
                <For each={list().columns}>{(column) => <TableHead scope="col">{column.title}</TableHead>}</For>
                <Show when={hasActions()}>
                  <TableHead scope="col">Change</TableHead>
                </Show>
              </TableRow>
            </TableHeader>
            <TableBody>
              <For each={list().rows} keyed={false}>
                {(row, line) => (
                  <TableRow>
                    <For each={row()} keyed={false}>
                      {(cell, index) => (
                        <TableCell
                          class={cn("align-top", list().columns[index]?.wraps && "min-w-24 whitespace-normal wrap-anywhere")}
                        >
                          <bdi>{cell()}</bdi>
                        </TableCell>
                      )}
                    </For>
                    <Show when={hasActions()}>
                      <TableCell class="align-top">
                        <ListActions edit={edit} index={line} name={row()[0]} />
                      </TableCell>
                    </Show>
                  </TableRow>
                )}
              </For>
            </TableBody>
          </Table>
        </ScrollRegion>
      </Show>
    </div>
  )
}
