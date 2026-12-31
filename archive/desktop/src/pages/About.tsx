import { Group, GroupRow, Page } from "@/components/chrome"
import type { UiSnapshot } from "@/lib/types"

type AboutProps = {
  snapshot: UiSnapshot
  autoRefresh: boolean
}

export function About({ autoRefresh }: AboutProps) {
  const refreshText = autoRefresh
    ? "On connect, every 15 s (auto-refresh on), and on Refresh data now"
    : "On connect and on Refresh data now (auto-refresh off)"

  const rows = [
    ["Data source", "TMP channel over SSH"],
    ["Writes", "None"],
    ["Refresh", refreshText],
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
