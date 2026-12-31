import { For, Show } from "solid-js"
import { Sections, ValueRow, Values } from "~/components/parts"
import { bandLabel } from "~/lib/information"
import { useDeco } from "~/state"

export function Wifi() {
  const snap = useDeco().snapshot
  return (
    <Sections>
      <Values title="Networks">
        <ValueRow label="Main" value={snap().ssid} />
        <ValueRow label="Guest" value={snap().guest} />
        <ValueRow label="IoT" value={snap().iot} />
        <ValueRow label="MLO" value={snap().mlo} />
      </Values>
      <Values title="Bands">
        <Show when={snap().wifi_bands.length > 0} fallback={<ValueRow label="Bands" value="" />}>
          <For each={snap().wifi_bands} keyed={false}>
            {(band) => <ValueRow label={band().label || "Band"} value={bandLabel(band())} />}
          </For>
        </Show>
      </Values>
      <Values title="Radio behaviour">
        <ValueRow label="Fast Roaming (802.11r)" value={snap().fast_roaming} />
        <ValueRow label="Beamforming" value={snap().beamforming} />
        <ValueRow label="Client Isolation" value={snap().client_isolation} />
      </Values>
    </Sections>
  )
}
