import { For, Show } from "solid-js"
import { MainRouter } from "~/old/components/main-router"
import { Sections, ValueRow, Values } from "~/old/components/parts"
import { SettingRow } from "~/old/components/setting-row"
import { bandLabel } from "~/lib/information"
import { useDeco } from "~/old/state"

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
        <SettingRow setting="fast_roaming" value={snap().fast_roaming} />
        <SettingRow setting="beamforming" value={snap().beamforming} />
        <SettingRow setting="client_isolation" value={snap().client_isolation} />
      </Values>
      <MainRouter does="Client Isolation" />
    </Sections>
  )
}
