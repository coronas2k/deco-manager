import { createMemo, For, Show } from "solid-js"
import { PickRow } from "~/components/change"
import { RateText } from "~/components/flow"
import { NOT_REPORTED, Panel, ValueRow } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { places, sameMac } from "~/lib/changes"
import { bandSignals, decoName, NO_RATE } from "~/lib/flow"
import { cpuLabel, memoryLabel, rateLabel } from "~/lib/format"
import { unitKey } from "~/lib/units"
import { AddressRow } from "~/panels/device"
import { useDeco } from "~/state"

/** One Deco. It keeps its last values when it is no longer reported. */
export function DecoPanel(props: { key: string }) {
  const deco = useDeco()
  const now = () => deco.network.home().decos.find((it) => it.key === props.key)
  const last = createMemo<{ deco: NonNullable<ReturnType<typeof now>>; online: string } | undefined>((before) => {
    const it = now()
    if (!it) return before
    const { clients, decoOf } = deco.network.home()
    const online = clients.filter((client) => client.online && decoOf(client) === it.key).length
    return { deco: it, online: deco.snapshot().clients_reported ? String(online) : NOT_REPORTED }
  })
  /** The button that was pressed is gone with its panel, so the focus goes to the new one. */
  const open = (key: string) => {
    deco.choose({ kind: "deco", key })
    document.querySelector<HTMLElement>(".panel h2")?.focus()
  }
  return (
    <Show when={last()}>
      {(shown) => {
        const it = () => shown().deco
        const unit = () => it().unit
        const state = () => {
          if (!now()) return "No longer reported by the Deco"
          const at = deco.past() ? ` at ${deco.view().time}` : ""
          return `${it().main ? "Main Deco" : "Satellite"}, ${unit().online ? "online" : "offline"}${at}`
        }
        const rate = (kbps: number | null) => (!unit().online ? NO_RATE : kbps === null ? NOT_REPORTED : rateLabel(kbps))
        const caption = () =>
          it().summed ? "This Deco reports no speed of its own. This is the sum of its devices." : undefined
        /** A satellite need not report these. */
        const load = (): [string, string | null][] => [
          ["CPU", cpuLabel(unit().cpu)],
          ["RAM", memoryLabel(unit().mem)],
        ]
        return (
          <Panel title={decoName(unit())} text={state()}>
            <dl>
              <ValueRow label="Download" caption={caption()}>
                <RateText text={rate(it().down)} />
              </ValueRow>
              <ValueRow label="Upload">
                <RateText text={rate(it().up)} />
              </ValueRow>
              <Show when={!it().main}>
                <ValueRow label="Connected through">
                  <Show when={it().through} fallback={NOT_REPORTED}>
                    {(parent) => (
                      <Button
                        variant="text"
                        class="max-w-full text-right wrap-anywhere whitespace-normal phone:min-h-0 pointer-coarse:relative pointer-coarse:min-h-0 pointer-coarse:after:absolute pointer-coarse:after:-inset-x-2 pointer-coarse:after:-inset-y-3.5"
                        onClick={() => open(unitKey(parent()))}
                      >
                        <bdi>{decoName(parent())}</bdi>
                      </Button>
                    )}
                  </Show>
                </ValueRow>
                <For
                  each={bandSignals(unit().signal)}
                  keyed={([band]) => band}
                  fallback={<ValueRow label="Signal">{unit().signal || NOT_REPORTED}</ValueRow>}
                >
                  {(signal) => <ValueRow label={`${signal()[0]} signal`}>{signal()[1]}</ValueRow>}
                </For>
              </Show>
              <For each={load().filter(([, value]) => it().main || value !== null)} keyed={([label]) => label}>
                {(row) => <ValueRow label={row()[0]}>{row()[1] ?? NOT_REPORTED}</ValueRow>}
              </For>
              <ValueRow label="Model">{unit().model || NOT_REPORTED}</ValueRow>
              <ValueRow label="Hardware">{unit().hardware || NOT_REPORTED}</ValueRow>
              <ValueRow label="Firmware">{unit().firmware || NOT_REPORTED}</ValueRow>
              <Show when={unit().need_upgrade}>
                <ValueRow label="Update" caption="Install it from the TP-Link Deco app.">
                  <span class="warn-text">{unit().new_version ? `${unit().new_version} is ready` : "An update is ready"}</span>
                </ValueRow>
              </Show>
              <AddressRow label="IP address" text={unit().ip} />
              <AddressRow label="MAC address" text={unit().mac} />
              <ValueRow label="Devices online">{shown().online}</ValueRow>
              <Show when={now() !== undefined && !deco.past()}>
                <Location mac={unit().mac} name={unit().nickname} />
              </Show>
            </dl>
          </Panel>
        )
      }}
    </Show>
  )
}

/** Where the Deco stands. One with a name of the user's own keeps it. */
function Location(props: { mac: string; name: string }) {
  const { settings } = useDeco()
  const now = () => settings.state()?.units.find((it) => sameMac(it.mac, props.mac))
  return (
    <Show when={now()}>
      {(it) => {
        const spot = () => `unit_location:${it().device_id}`
        return (
          <PickRow
            spot={spot()}
            label="Location"
            value={props.name || NOT_REPORTED}
            editable={it().place !== null}
            reason={it().refusal ?? ""}
            options={places}
            chosen={it().place ?? ""}
            onPick={(preset) =>
              void settings.apply(spot(), { kind: "unit_location", device_id: it().device_id, preset }, it().seen)
            }
          />
        )
      }}
    </Show>
  )
}
