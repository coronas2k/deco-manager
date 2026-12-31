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
        <ValueRow label="Writes" value="None" />
        <ValueRow
          label="Refresh"
          value={
            deco.autoRefresh() === "on"
              ? "On connect, every 15 s (auto-refresh on), and on Refresh data now"
              : "On connect and on Refresh data now (auto-refresh off)"
          }
        />
      </Values>
      <p class="text-muted-foreground">
        Deco shows information from your router. It cannot change router settings.
      </p>
    </Sections>
  )
}
