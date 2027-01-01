import { Match, Show, Switch } from "solid-js"
import { Copyable } from "~/components/copy-button"
import { ForgetLogin } from "~/components/forget-login"
import { IconChevronRight } from "~/components/icons"
import { NOT_REPORTED, Panel, ValueRow } from "~/components/parts"
import { tryAgain } from "~/components/strip"
import { Button } from "~/components/ui/button"
import { Switch as Toggle } from "~/components/ui/switch"
import { callSummary } from "~/lib/call-log"
import { CANNOT_SAVE } from "~/lib/login-text"
import { useDeco } from "~/state"

/** The connection while there is data. Without data it is a page: pages/gate.tsx. */
export function ConnectionPanel() {
  const deco = useDeco()
  const state = () => deco.view().state
  /** Without the server nobody knows the rest, and no button would work. */
  const known = () => state() !== "server_gone"
  const host = () => deco.snapshot().host
  return (
    <Panel title="Connection" text={deco.view().word}>
      <dl>
        <Show when={known()}>
          <ValueRow label="Deco address">
            <Show when={host()} fallback={NOT_REPORTED}>
              <Copyable text={host()} label="Deco address" />
            </Show>
          </ValueRow>
          <ValueRow label="Account" caption={deco.snapshot().connection.login_not_saved ? CANNOT_SAVE : undefined}>
            {deco.login()?.email || "Not saved"}
          </ValueRow>
        </Show>
        <ValueRow label="Last update">{deco.view().time || NOT_REPORTED}</ValueRow>
      </dl>
      <div class="row" data-switch>
        <span>
          Auto-refresh
          <small>Every 30 s, while Deco is on screen</small>
        </span>
        <Toggle
          aria-label="Auto-refresh"
          checked={deco.autoRefresh() === "on"}
          onCheckedChange={(on) => deco.setAutoRefresh(on ? "on" : "off")}
        >
          {deco.autoRefresh() === "on" ? "On" : "Off"}
        </Toggle>
      </div>
      <button type="button" class="row" data-opener="log" onClick={() => deco.showLog("log")}>
        <span>Log</span>
        <span class="value">
          {callSummary(deco.snapshot().log)}
          <IconChevronRight size={16} />
        </span>
      </button>
      <Show when={known()}>
        <div class="panel-actions">
          <Switch
            fallback={
              <>
                <Button variant="outline" aria-describedby="pause-text" onClick={deco.pause}>
                  Pause
                </Button>
                <p id="pause-text" class="muted -mt-1 mb-1.5">
                  Lets the TP-Link Deco app sign in.
                </p>
              </>
            }
          >
            <Match when={state() === "locked" || state() === "host_key_changed"}>{null}</Match>
            <Match when={state() === "paused"}>
              <Button onClick={deco.resume}>Resume</Button>
            </Match>
            <Match when={state() === "unreachable" || state() === "failed"}>
              <Button onClick={() => tryAgain(deco)}>Try again</Button>
            </Match>
          </Switch>
          <Button variant="outline" onClick={deco.disconnect}>
            Disconnect
          </Button>
          <ForgetLogin />
        </div>
      </Show>
    </Panel>
  )
}
