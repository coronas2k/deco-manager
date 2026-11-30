import { Group, GroupRow, Page } from "@/components/chrome"
import type { UiSnapshot } from "@/lib/types"

type AboutProps = {
  snapshot: UiSnapshot
}

export function About(_props: AboutProps) {
  const rows = [
    ["Data source", "TMP channel over SSH"],
    ["Writes", "None"],
    ["Refresh", "On connect and on Refresh data now"],
  ] as const

  return (
    <Page title="About">
      <Group>
        {rows.map(([label, value], index) => (
          <GroupRow
            key={label}
            label={label}
            value={value}
            divided={index < rows.length - 1}
          />
        ))}
      </Group>
    </Page>
  )
}
