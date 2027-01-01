import { For, Match, Show, Switch } from "solid-js"
import { IconNext } from "~/components/icons"
import { PanelHeader, Question, ValueRow } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { Switch as Toggle } from "~/components/ui/switch"
import { BANDS, type Client, type Unit } from "~/data"
import { rate } from "~/lib/format"
import { ADDRESS, EMAIL, useFlow } from "~/state"

/** Beside the page on a wide window, over it on a narrow one. */
export function Panel() {
  const flow = useFlow()
  const client = () => flow.home.clients.find((it) => it.id === flow.ui.selected)
  return (
    <Switch>
      <Match when={flow.ui.selected === "conn"}>
        <ConnectionPanel />
      </Match>
      <Match when={client()}>{(it) => <ClientPanel client={it()} />}</Match>
      <Match when={flow.unit(flow.ui.selected)}>{(it) => <UnitPanel unit={it()} />}</Match>
    </Switch>
  )
}

function ClientPanel(props: { client: Client }) {
  const flow = useFlow()
  const path = () => {
    const names: string[] = []
    for (let it = flow.unit(props.client.unit); it; it = flow.unit(it.parent)) names.unshift(it.name)
    return ["Internet", ...(flow.ap() ? ["Router"] : []), ...names].join(" → ")
  }
  return (
    <aside class="panel" aria-label={props.client.name}>
      <PanelHeader
        title={props.client.name}
        text={`${props.client.kind}, ${flow.isOn(props.client) ? "online" : "offline"}${flow.past() ? ` at ${flow.time()}` : ""}`}
      />
      <dl>
        <ValueRow label="Download">{rate(flow.down(props.client))}</ValueRow>
        <ValueRow label="Upload">{rate(flow.up(props.client))}</ValueRow>
        <ValueRow label="Path">{path()}</ValueRow>
        <ValueRow label="Link">{BANDS[props.client.band]}</ValueRow>
        <ValueRow label="IP address">{props.client.ip}</ValueRow>
        <ValueRow label="MAC address">{props.client.mac}</ValueRow>
        <ValueRow label="Internet access">{props.client.paused ? "Paused" : "Allowed"}</ValueRow>
        <ValueRow label="Priority">{props.client.priority ? "On" : "Off"}</ValueRow>
      </dl>
    </aside>
  )
}

function UnitPanel(props: { unit: Unit }) {
  const flow = useFlow()
  return (
    <aside class="panel" aria-label={props.unit.name}>
      <PanelHeader
        title={props.unit.name}
        text={`${props.unit.parent ? "Satellite" : "Main Deco"}, ${flow.unitOn(props.unit) ? "online" : "offline"}${flow.past() ? ` at ${flow.time()}` : ""}`}
      />
      <dl>
        <ValueRow label="Download">{rate(flow.total(props.unit.id, flow.down))}</ValueRow>
        <ValueRow label="Upload">{rate(flow.total(props.unit.id, flow.up))}</ValueRow>
        <Show
          when={flow.unit(props.unit.parent)}
          fallback={
            <>
              <ValueRow label="CPU">{props.unit.cpu}%</ValueRow>
              <ValueRow label="RAM">{props.unit.ram}%</ValueRow>
            </>
          }
        >
          {(parent) => (
            <ValueRow label="Connected through">
              <Button variant="text" class="phone:min-h-0 pointer-coarse:relative pointer-coarse:min-h-0 pointer-coarse:after:absolute pointer-coarse:after:-inset-x-2 pointer-coarse:after:-inset-y-3.5" onClick={() => flow.select(parent().id)}>
                {parent().name}
              </Button>
            </ValueRow>
          )}
        </Show>
        <For each={props.unit.signal}>{([band, level]) => <ValueRow label={`${band} signal`}>{level} of 3</ValueRow>}</For>
        <ValueRow label="Model">{props.unit.model}</ValueRow>
        <ValueRow label="Firmware">{props.unit.firmware}</ValueRow>
        <Show when={props.unit.next}>
          <ValueRow label="Update">
            <span class="warn-text">{props.unit.next} is ready</span>
          </ValueRow>
        </Show>
        <ValueRow label="IP address">{props.unit.ip}</ValueRow>
        <ValueRow label="MAC address">{props.unit.mac}</ValueRow>
        <ValueRow label="Devices online">{flow.clientsOf(props.unit.id).filter(flow.isOn).length}</ValueRow>
      </dl>
    </aside>
  )
}

function ConnectionPanel() {
  const flow = useFlow()
  const state = () => flow.ui.state
  return (
    <aside class="panel" aria-label="Connection">
      <PanelHeader title="Connection" text={flow.status().word} />
      <dl>
        <Show when={state() !== "server"}>
          <ValueRow label="Deco address">{ADDRESS}</ValueRow>
          <ValueRow label="Account">{EMAIL}</ValueRow>
        </Show>
        <ValueRow label="Last update">{flow.time()}</ValueRow>
      </dl>
      <div class="row" data-switch>
        <span>
          Auto-refresh
          <small>Every 30 s, while Deco is on screen</small>
        </span>
        <Toggle
          aria-label="Auto-refresh"
          checked={flow.ui.autoRefresh}
          onCheckedChange={(on) =>
            flow.setUi((d) => {
              d.autoRefresh = on
            })
          }
        >
          {flow.ui.autoRefresh ? "On" : "Off"}
        </Toggle>
      </div>
      <LogLink />
      <Show when={state() !== "server"}>
        <div class="panel-actions">
          <Switch
            fallback={
              <>
                <Button variant="outline" onClick={flow.pause}>
                  Pause
                </Button>
                <p class="muted -mt-1 mb-1.5">Lets the TP-Link Deco app sign in.</p>
              </>
            }
          >
            <Match when={state() === "locked" || state() === "identity"}>{null}</Match>
            <Match when={state() === "paused"}>
              <Button onClick={flow.renew}>Resume</Button>
            </Match>
            <Match when={state() === "unreachable" || state() === "failed"}>
              <Button onClick={flow.retry}>Try again</Button>
            </Match>
          </Switch>
          <Button variant="outline" onClick={flow.leave}>
            Disconnect
          </Button>
          <Button variant="outline" onClick={() => flow.askFor("forget")}>
            Forget saved login
          </Button>
          <Show when={flow.ui.question === "forget"}>
            <Question
              text="The address, email and password are removed from this device. You will need the password to connect again."
              action="Forget login"
              cancel="Cancel"
              onAction={flow.forget}
            />
          </Show>
        </div>
      </Show>
    </aside>
  )
}

function LogLink() {
  const flow = useFlow()
  const failed = () => flow.calls().filter((it) => !it.ok).length
  return (
    <button type="button" class="row" onClick={flow.showLog}>
      <span>Log</span>
      <span class="value">
        {failed() ? `${flow.calls().length - failed()} ok, ${failed()} failed` : `${flow.calls().length} calls`}
        <IconNext size={16} />
      </span>
    </button>
  )
}
