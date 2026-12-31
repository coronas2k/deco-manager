import { Sections, ValueRow, Values } from "~/components/parts"
import { useDeco } from "~/state"
import { version } from "../../package.json"

export function About() {
  const deco = useDeco()
  return (
    <Sections>
      <Values title="Deco">
        <ValueRow label="Version" value={version} />
        <ValueRow label="Data source" value="TMP channel over SSH" />
        <ValueRow label="Writes" value="Night mode of the status light" />
        <ValueRow
          label="Refresh"
          value={
            deco.autoRefresh() === "on"
              ? "On connect, every 30 s (auto-refresh on), and on Refresh data now"
              : "On connect and on Refresh data now (auto-refresh off)"
          }
        />
      </Values>
      <p class="text-muted-foreground">
        Deco shows information from your router. The only router setting it can change is night mode of the status light.
      </p>
    </Sections>
  )
}
