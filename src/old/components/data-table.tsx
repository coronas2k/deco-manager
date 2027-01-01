import { For, Show } from "solid-js"
import { EmptyLine, SectionHeading } from "~/old/components/parts"
import { ScrollRegion } from "~/old/components/scroll-region"

export type Column<T> = {
  title: string
  text: (row: T) => string
  /** A name may wrap. An address or a port may not. */
  wraps?: boolean
}

/** A titled table. In a narrow window only the table scrolls sideways. */
export function DataTable<T>(props: {
  title: string
  columns: Column<T>[]
  rows: T[]
  reported: boolean
  empty: string
}) {
  return (
    <section class="max-w-[60rem] min-w-0">
      <SectionHeading title={props.title} count={props.reported ? props.rows.length : undefined} />
      <Show
        when={props.reported && props.rows.length > 0}
        fallback={<EmptyLine text={props.reported ? props.empty : "Not reported"} />}
      >
        <ScrollRegion label={props.title} class="overflow-x-auto overscroll-x-contain">
          <table class="data-table">
            <caption class="sr-only">{props.title}</caption>
            <thead>
              <tr>
                <For each={props.columns}>{(column) => <th scope="col">{column.title}</th>}</For>
              </tr>
            </thead>
            <tbody>
              <For each={props.rows} keyed={false}>
                {(row) => (
                  <tr>
                    <For each={props.columns}>
                      {(column) => (
                        <td>
                          <bdi class={column.wraps ? "block min-w-32 text-left wrap-anywhere" : "whitespace-nowrap"}>
                            {column.text(row()) || "—"}
                          </bdi>
                        </td>
                      )}
                    </For>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </ScrollRegion>
      </Show>
    </section>
  )
}
