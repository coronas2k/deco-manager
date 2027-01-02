import { createMemo, Show } from "solid-js"
import { FormRow, SwitchRow } from "~/components/change"
import { Copyable } from "~/components/copy-button"
import { RateText } from "~/components/flow"
import { NOT_REPORTED, Panel, ValueRow } from "~/components/parts"
import { sameMac } from "~/lib/changes"
import { clientName } from "~/lib/clients"
import { NO_RATE, pathTo } from "~/lib/flow"
import { connLabel, isPrivateMac, kindLabel, rateLabel } from "~/lib/format"
import { isAccessPoint } from "~/lib/mode"
import { clientKey } from "~/lib/overview"
import { useDeco } from "~/state"

/** One device. It keeps its last values when the Deco no longer reports it. */
export function DevicePanel(props: { key: string }) {
  const deco = useDeco()
  const client = () => deco.network.home().clients.find((it) => clientKey(it) === props.key)
  const last = createMemo<{ client: NonNullable<ReturnType<typeof client>>; path: string } | undefined>((before) => {
    const it = client()
    if (!it) return before
    const home = deco.network.home()
    const names = pathTo(home, home.decoOf(it))
    const start = isAccessPoint(deco.snapshot()) ? ["Internet", "Router"] : ["Internet"]
    return { client: it, path: names.length > 0 ? [...start, ...names].join(" → ") : NOT_REPORTED }
  })
  return (
    <Show when={last()}>
      {(shown) => {
        const it = () => shown().client
        const state = () => {
          if (!client()) return "No longer reported by the Deco"
          const word = `${it().online ? "online" : "offline"}${deco.past() ? ` at ${deco.view().time}` : ""}`
          const kind = kindLabel(it().kind)
          return kind ? `${kind}, ${word}` : word.charAt(0).toUpperCase() + word.slice(1)
        }
        const rate = (kbps: number) => (it().online ? rateLabel(kbps) : NO_RATE)
        return (
          <Panel title={clientName(it())} text={state()}>
            <dl>
              <ValueRow label="Download">
                <RateText text={rate(it().down_kbps)} />
              </ValueRow>
              <ValueRow label="Upload">
                <RateText text={rate(it().up_kbps)} />
              </ValueRow>
              <ValueRow label="Path">{shown().path}</ValueRow>
              <ValueRow label="Link">{connLabel(it().interface) || NOT_REPORTED}</ValueRow>
              <AddressRow label="IP address" text={it().ip} />
              <AddressRow label="MAC address" text={it().mac} caption={isPrivateMac(it().mac) ? "Private MAC" : undefined} />
              <ValueRow label="Internet access">{it().internet_paused ? "Paused" : "Allowed"}</ValueRow>
              <ValueRow label="Priority">{it().enable_priority ? "On" : "Off"}</ValueRow>
              <Show when={client() !== undefined && !deco.past()}>
                <DeviceChanges mac={it().mac} name={clientName(it())} />
              </Show>
            </dl>
          </Panel>
        )
      }}
    </Show>
  )
}

/** What the user can change about one device. Rows inside the `<dl>`. */
function DeviceChanges(props: { mac: string; name: string }) {
  const { settings } = useDeco()
  const now = () => settings.state()?.clients.find((it) => sameMac(it.mac, props.mac))
  return (
    <Show when={now()}>
      {(it) => {
        const spot = (kind: string) => `${kind}:${it().mac}`
        return (
          <>
            <FormRow
              spot={spot("client_name")}
              label="Name"
              value={props.name}
              editable={it().rename_refusal === null}
              reason={it().rename_refusal ?? ""}
              title="Change the name"
              fields={[{ name: "name", label: "Name", value: props.name }]}
              onSend={({ name }) =>
                settings.apply(spot("client_name"), { kind: "client_rename", mac: it().mac, name }, it().seen)
              }
            />
            <Show when={it().mesh.on !== null || it().mesh.refusal}>
              <SwitchRow
                spot={spot("client_mesh")}
                label="Mesh steering"
                value="Lets the Decos move this device to a better one"
                on={it().mesh.on}
                reason={it().mesh.refusal ?? ""}
                onSend={(enabled) =>
                  void settings.apply(spot("client_mesh"), { kind: "client_mesh", mac: it().mac, enabled }, it().seen)
                }
              />
            </Show>
          </>
        )
      }}
    </Show>
  )
}

/** An address with a button that copies it. */
export const AddressRow = (props: { label: string; text: string; caption?: string }) => (
  <ValueRow label={props.label} caption={props.caption}>
    <Show when={props.text} fallback={NOT_REPORTED}>
      <Copyable text={props.text} label={props.label} />
    </Show>
  </ValueRow>
)
