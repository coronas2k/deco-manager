import { createMemo, Show } from "solid-js"
import type { Offer } from "~/bindings/Offer"
import { ChangeRow, FormRow, SwitchRow, useChange } from "~/components/change"
import { Copyable } from "~/components/copy-button"
import { RateText } from "~/components/flow"
import { NOT_REPORTED, Panel, Question, ValueRow } from "~/components/parts"
import { Button } from "~/components/ui/button"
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
              <Show
                when={client() !== undefined && !deco.past()}
                fallback={<ValueRow label="Priority">{it().enable_priority ? "On" : "Off"}</ValueRow>}
              >
                <DeviceChanges mac={it().mac} name={clientName(it())} priority={it().enable_priority} />
              </Show>
            </dl>
          </Panel>
        )
      }}
    </Show>
  )
}

/** What the user can change about one device. Rows inside the `<dl>`. */
function DeviceChanges(props: { mac: string; name: string; priority: boolean }) {
  const { settings } = useDeco()
  const now = () => settings.state()?.clients.find((it) => sameMac(it.mac, props.mac))
  const priority = () => (props.priority ? "On" : "Off")
  return (
    <Show when={now()} fallback={<ValueRow label="Priority">{priority()}</ValueRow>}>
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
                  settings.apply(spot("client_mesh"), { kind: "client_mesh", mac: it().mac, enabled }, it().seen)
                }
              />
            </Show>
            <Show when={offered(it().pinned)}>
              <SwitchRow
                spot={spot("client_link")}
                label="Fixed Deco and band"
                value={it().pinned.on === null ? NOT_REPORTED : ""}
                on={it().pinned.on}
                reason={it().pinned.refusal ?? ""}
                word={(to) => (to ? "PIN" : undefined)}
                warning={(to) =>
                  to
                    ? `${props.name} can then join nowhere else, also when this Deco is off or out of reach.`
                    : `${props.name} may lose Wi-Fi for a moment. Then it picks a Deco and a band by itself again.`
                }
                onSend={(pin_current, word) =>
                  settings.apply(
                    spot("client_link"),
                    { kind: "client_link_priority", mac: it().mac, pin_current, confirm_word: pin_current ? word : null },
                    it().seen,
                  )
                }
              />
            </Show>
            <Show when={offered(it().priority)} fallback={<ValueRow label="Priority">{priority()}</ValueRow>}>
              <SwitchRow
                spot={spot("client_priority")}
                label="High priority"
                value={it().priority.on === null ? priority() : "For one hour"}
                on={it().priority.on}
                reason={it().priority.refusal ?? ""}
                onSend={(enabled) =>
                  settings.apply(spot("client_priority"), { kind: "client_priority", mac: it().mac, enabled }, it().seen)
                }
              />
            </Show>
            <Show when={offered(it().isolated)}>
              <SwitchRow
                spot={spot("client_isolated")}
                label="Client isolation"
                value={it().isolated.on === null ? NOT_REPORTED : ""}
                on={it().isolated.on}
                reason={it().isolated.refusal ?? ""}
                warning={(to) =>
                  to
                    ? `Isolate ${props.name}? After about 7 seconds this device will keep internet access but lose access to everything on your local network.`
                    : undefined
                }
                onSend={(enabled) =>
                  settings.apply(spot("client_isolated"), { kind: "client_isolate", mac: it().mac, enabled }, it().seen)
                }
              />
            </Show>
            <BlockRow mac={it().mac} name={props.name} refusal={it().block_refusal} seen={it().seen} />
          </>
        )
      }}
    </Show>
  )
}

/** Without either, the Deco does not tell it or does not have it in this mode. */
const offered = (it: Offer) => it.on !== null || Boolean(it.refusal)

/** Only blocks. The way back is the list of blocked devices, because the Deco shows such a device as offline. */
function BlockRow(props: { mac: string; name: string; refusal: string | null; seen: string }) {
  const deco = useDeco()
  const change = useChange(() => "blocked")
  const blocked = () => deco.snapshot().blocked_clients.some((it) => sameMac(it.mac, props.mac))
  const id = () => `block:${props.mac}`
  const can = () => props.refusal === null && !blocked()
  return (
    <ChangeRow
      spot="blocked"
      label="Access to the network"
      value={can() ? undefined : blocked() ? "Blocked" : "Allowed"}
      caption={change.underway()}
      control={
        <Button
          variant="text"
          aria-label={`Block ${props.name}`}
          data-opener={id()}
          aria-disabled={change.blocked() ? "true" : undefined}
          onClick={() => !change.blocked() && deco.ask(id())}
        >
          Block
        </Button>
      }
      reason={can() ? change.other() : blocked() ? "You can let it in again in Settings, Blocked devices." : (props.refusal ?? "")}
      open={can() && deco.question() === id()}
    >
      <Question
        text={`Block ${props.name}? This device will immediately lose access to your network.`}
        action="Block it"
        cancel="Keep it"
        onAction={() => {
          deco.cancelQuestion()
          if (!change.blocked()) void deco.settings.apply("blocked", { kind: "client_block", mac: props.mac }, props.seen)
        }}
      />
    </ChangeRow>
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
