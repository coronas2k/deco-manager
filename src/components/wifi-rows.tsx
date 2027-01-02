import { Show } from "solid-js"
import type { Offer } from "~/bindings/Offer"
import { FormRow, PickRow, SwitchRow, wordField } from "~/components/change"
import { bandChoices, bandsLabel, guestTimes, inMbps, spotLabel, typedKbps } from "~/lib/changes"
import { rateLabel } from "~/lib/format"
import type { Row } from "~/lib/settings-rows"
import { useDeco } from "~/state"

/** Rows of Settings that are more than one switch: the guest network, multi-link, ECO mode and QoS. C-23, C-29. */
type Props = { row: Row }

const WIFI_DROPS =
  "Wi-Fi drops for about 10 to 30 seconds for every wireless device, also this computer if it uses Wi-Fi. They connect again by themselves."
const NO_OFFER: Offer = { on: null, refusal: null }

/** The switch tells the first word already. */
const besideSwitch = (value: string, on: boolean | null) => (on === null ? value : value.replace(/^(On|Off) · /, ""))

/** What can be changed now. Old data gives nothing. */
function useNow() {
  const deco = useDeco()
  const now = () => (deco.past() ? null : deco.settings.state())
  return { now, apply: deco.settings.apply }
}

export function GuestRows(props: Props) {
  const { now, apply } = useNow()
  const guest = () => now()?.guest ?? null
  const seen = () => guest()?.seen ?? ""
  const power = () => guest()?.power ?? NO_OFFER
  const waits = () => guest()?.only_while_off ?? null
  /** -1 in one direction means that only the other one has a limit. */
  const rate = (kbps: number) => (kbps > 0 ? rateLabel(kbps) : "no limit")
  return (
    <>
      <SwitchRow
        spot="guest_power"
        rowId={props.row.id}
        label={props.row.label}
        value={besideSwitch(props.row.value, power().on)}
        on={power().on}
        reason={power().refusal ?? ""}
        warning={() => WIFI_DROPS}
        onSend={(enabled) => apply("guest_power", { kind: "guest_enable", enabled }, seen())}
      />
      <Show when={guest()?.time != null}>
        <PickRow
          spot="guest_time"
          label={spotLabel("guest_time")}
          value=""
          editable
          options={guestTimes}
          chosen={String(guest()?.time)}
          warning={WIFI_DROPS}
          onPick={(seconds) => void apply("guest_time", { kind: "guest_duration", seconds: Number(seconds) }, seen())}
        />
      </Show>
      <Show when={guest()?.isolated != null}>
        <SwitchRow
          spot="guest_isolation"
          label={spotLabel("guest_isolation")}
          value={waits() ? (guest()?.isolated ? "On" : "Off") : "Keeps guests away from the devices at home"}
          on={waits() ? null : (guest()?.isolated ?? null)}
          reason={waits() ?? ""}
          warning={() => WIFI_DROPS}
          onSend={(enabled) => apply("guest_isolation", { kind: "guest_isolation", enabled }, seen())}
        />
      </Show>
      <Show when={guest()?.limit}>
        {(limit) => (
          <FormRow
            spot="guest_limit"
            label={spotLabel("guest_limit")}
            value={limit().on ? `${rate(limit().down)} down, ${rate(limit().up)} up` : "Off"}
            editable={waits() === null}
            reason={waits() ?? ""}
            title="Change the guest speed limit"
            text={`From 1 to 1000 Mbps. Leave both empty for no limit. ${WIFI_DROPS}`}
            fields={[
              { name: "down", label: "Download in Mbps", value: limit().on ? inMbps(limit().down, 1000) : "", numeric: true },
              { name: "up", label: "Upload in Mbps", value: limit().on ? inMbps(limit().up, 1000) : "", numeric: true },
            ]}
            onSend={({ down, up }) => {
              const enable = Boolean(down.trim() || up.trim())
              const [downstream_kbps, upstream_kbps] = enable ? [typedKbps(down, 1000), typedKbps(up, 1000)] : [-1, -1]
              return apply("guest_limit", { kind: "guest_bandwidth", enable, downstream_kbps, upstream_kbps }, seen())
            }}
          />
        )}
      </Show>
    </>
  )
}

const MLO_DROPS = "Multi-link (MLO) Wi-Fi drops briefly while the Deco applies this change. Devices reconnect by themselves."

export function MloRows(props: Props) {
  const { now, apply } = useNow()
  const mlo = () => now()?.mlo ?? null
  const power = () => mlo()?.power ?? NO_OFFER
  const send = (enabled: boolean, bands: string[]) => apply("mlo", { kind: "mlo_update", enabled, bands }, mlo()?.seen ?? "")
  const turn = (to: boolean) => {
    const { bands, choices } = mlo() ?? { bands: [], choices: [] }
    return send(to, to && bands.length < 2 ? choices : bands)
  }
  return (
    <>
      <SwitchRow
        spot="mlo"
        label={props.row.label}
        value={besideSwitch(props.row.value, power().on)}
        on={power().on}
        reason={power().refusal ?? ""}
        warning={() => MLO_DROPS}
        onSend={turn}
      />
      <Show when={power().on && (mlo()?.choices.length ?? 0) > 2}>
        <PickRow
          // The row above tells how a change of either went.
          spot="mlo"
          rowId="mlo-bands"
          quiet
          label="Multi-link bands"
          value=""
          editable
          options={bandChoices(mlo()?.choices ?? []).map((it) => [it.join(" "), bandsLabel(it)])}
          chosen={(mlo()?.choices ?? []).filter((it) => mlo()?.bands.includes(it)).join(" ")}
          warning={MLO_DROPS}
          onPick={(bands) => void send(true, bands.split(" "))}
        />
      </Show>
    </>
  )
}

export function EcoRow(props: Props) {
  const { now, apply } = useNow()
  const eco = () => now()?.eco ?? null
  return (
    <SwitchRow
      spot="eco_mode"
      rowId={props.row.id}
      label={props.row.label}
      value={props.row.value}
      on={eco()?.power.on ?? null}
      reason={eco()?.power.refusal ?? ""}
      word={() => "ECO"}
      warning={(to) => `ECO mode drops 2.4 GHz Wi-Fi for 15 to 30 seconds.${to ? " It then saves power all day." : ""}`}
      onSend={(enabled, confirm_word) =>
        apply("eco_mode", { kind: "eco_mode", enabled, confirm_word }, eco()?.seen ?? "")
      }
    />
  )
}

export function QosRow(props: Props) {
  const { now, apply } = useNow()
  const qos = () => now()?.qos ?? null
  const most = () => `At most ${inMbps(qos()?.down_most ?? 0, 1024)} Mbps down and ${inMbps(qos()?.up_most ?? 0, 1024)} Mbps up.`
  return (
    <FormRow
      spot="qos_rates"
      rowId={props.row.id}
      label={props.row.label}
      value={props.row.value}
      editable={qos() !== null && qos()?.refusal === null}
      reason={qos()?.refusal ?? ""}
      title="Change the QoS bandwidth"
      text={`Changing QoS bandwidth limits applies immediately to your internet connection. Entering a value that is too low can slow down the whole network. ${most()}`}
      fields={[
        { name: "down", label: "Download in Mbps", value: inMbps(qos()?.down ?? 0, 1024), numeric: true },
        { name: "up", label: "Upload in Mbps", value: inMbps(qos()?.up ?? 0, 1024), numeric: true },
        wordField("QOS"),
      ]}
      onSend={({ down, up, word }) =>
        apply(
          "qos_rates",
          {
            kind: "qos_bandwidth",
            downstream_kbps: typedKbps(down, 1024),
            upstream_kbps: typedKbps(up, 1024),
            confirm_word: word,
          },
          qos()?.seen ?? "",
        )
      }
    />
  )
}
