import { type ComponentProps } from "@solidjs/web"

import { cn } from "~/lib/utils"

type TableProps = ComponentProps<"table">

// Without the scrolling box that Solid UI puts around a table: the header could not stay
// at the top of the page in it, and this table never scrolls sideways.
const Table = (props: TableProps) => (
  <table data-slot="table" {...props} class={cn("w-full text-body", props.class)} />
)

const TableHeader = (props: ComponentProps<"thead">) => (
  <thead
    data-slot="table-header"
    {...props}
    class={props.class}
  />
)

const TableBody = (props: ComponentProps<"tbody">) => (
  <tbody
    data-slot="table-body"
    {...props}
    class={props.class}
  />
)

const TableFooter = (props: ComponentProps<"tfoot">) => (
  <tfoot
    data-slot="table-footer"
    {...props}
    class={cn("border-t bg-muted/50 font-medium [&>tr]:last:border-b-0", props.class)}
  />
)

const TableRow = (props: ComponentProps<"tr">) => (
  <tr
    data-slot="table-row"
    {...props}
    class={props.class}
  />
)

const TableHead = (props: ComponentProps<"th">) => (
  <th
    data-slot="table-head"
    {...props}
    class={cn("text-start align-middle font-medium whitespace-nowrap", props.class)}
  />
)

const TableCell = (props: ComponentProps<"td">) => (
  <td
    data-slot="table-cell"
    {...props}
    class={cn("align-middle whitespace-nowrap", props.class)}
  />
)

const TableCaption = (props: ComponentProps<"caption">) => (
  <caption
    data-slot="table-caption"
    {...props}
    class={cn("mt-4 text-sm text-muted-foreground", props.class)}
  />
)

export {
  Table,
  TableBody,
  TableCaption,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
  type TableProps
}
