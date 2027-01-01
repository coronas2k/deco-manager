import type { JSX } from "@solidjs/web"
import type { Setting } from "~/bindings/Setting"
import { BackButton } from "~/components/parts"
import { isAccessPoint } from "~/lib/mode"
import { SETTING_NAMES } from "~/lib/setting-names"
import { SETTINGS } from "~/lib/settings"
import { useDeco } from "~/state"
import { version } from "../../package.json"

export function About() {
  const deco = useDeco()
  const settings = () =>
    (Object.keys(SETTINGS) as Setting[])
      .filter((it) => !SETTINGS[it].routerOnly || !isAccessPoint(deco.snapshot()))
      .map((it) => SETTING_NAMES[it])
      .join(", ")
  return (
    <div class="page max-w-160">
      <BackButton />
      <h1 tabindex="-1">About Deco</h1>
      <p class="mt-2.5 mb-5 max-w-prose">
        Deco shows information from your router. It changes only the settings listed here, and only when you use their
        switch.
      </p>
      <dl>
        <Row label="Version">{version}</Row>
        <Row label="Settings it can change">{settings()}</Row>
        <Row label="Data source">TMP channel over SSH</Row>
        <Row label="Refresh">
          {deco.autoRefresh() === "on"
            ? "When it connects, every 30 s, and when you press Refresh. The client list every 2 min."
            : "When it connects and when you press Refresh."}
        </Row>
      </dl>
    </div>
  )
}

const Row = (props: { label: string; children: JSX.Element }) => (
  <div class="row about-row">
    <dt>{props.label}</dt>
    <dd class="value">{props.children}</dd>
  </div>
)
