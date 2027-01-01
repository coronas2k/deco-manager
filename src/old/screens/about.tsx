import { Sections, ValueRow, Values } from "~/old/components/parts"
import { isAccessPoint } from "~/lib/mode"
import { SETTINGS } from "~/lib/settings"
import { useDeco } from "~/old/state"
import { version } from "../../../package.json"

export function About() {
  const deco = useDeco()
  const writes = () =>
    Object.values(SETTINGS)
      .filter((it) => !it.routerOnly || !isAccessPoint(deco.snapshot()))
      .map((it) => it.name)
      .join(", ")
  return (
    <Sections>
      <Values title="Deco">
        <ValueRow label="Version" value={version} />
        <ValueRow label="Data source" value="TMP channel over SSH" />
        <ValueRow label="Writes" value={writes()} />
        <ValueRow
          label="Refresh"
          value={
            deco.autoRefresh() === "on"
              ? "On connect, every 30 s, the client list every 2 min (auto-refresh on), and on Refresh data now"
              : "On connect and on Refresh data now (auto-refresh off)"
          }
        />
      </Values>
      <p class="max-w-prose text-muted-foreground">
        Deco shows information from your router. It changes only the settings listed under Writes, and only when you use
        their switch.
      </p>
    </Sections>
  )
}
