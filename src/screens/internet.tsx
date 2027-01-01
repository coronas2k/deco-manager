import { Show } from "solid-js"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { Figure, Figures, Row, SectionHeading, Sections, StatusDot, ValueRow, Values } from "~/components/parts"
import type { Tone } from "~/lib/connection"
import { addressIn, formatTimestamp, speedLabel } from "~/lib/format"
import { latencyLabel, qosLabel, speedTestState } from "~/lib/information"
import { useDeco } from "~/state"

const STATUS: Record<string, [Tone, string]> = {
  online: ["ok", "Online"],
  offline: ["destructive", "Offline"],
}

export function Internet() {
  const deco = useDeco()
  const snap = deco.snapshot
  const status = () => STATUS[snap().internet] ?? ["idle", "Not reported"]
  return (
    <Sections>
      <Values title="Connection">
        <Row label="Status">
          <StatusDot tone={deco.view().outdated ? "idle" : status()[0]} class="mt-[calc((1lh-0.5rem)/2)]" />
          <span>{status()[1]}</span>
        </Row>
        <ValueRow label="WAN" value={snap().wan} copy={addressIn(snap().wan)} />
        <ValueRow label="Gateway" value={snap().gateway} copy={addressIn(snap().gateway)} />
        <ValueRow label="DNS" value={snap().dns} />
        <ValueRow label="IPv6" value={snap().ipv6} copy={addressIn(snap().ipv6)} />
        <ValueRow label="Secure DNS (DoH)" value={snap().doh} />
      </Values>
      <Values title="WAN port and address">
        <ValueRow label="Fixed WAN Port" value={snap().fixed_wan_port} />
        <ValueRow label="MAC Clone" value={snap().mac_clone} />
        <ValueRow label="IPTV / VLAN" value={snap().iptv_vlan} />
        <ValueRow label="DDNS" value={snap().ddns} />
      </Values>
      <SpeedTest snapshot={snap()} />
      <Values title="Traffic and backup">
        <ValueRow label="QoS bandwidth setting" value={qosLabel(snap().qos_down, snap().qos_up)} />
        <ValueRow label="DPI / AI-QoS" value={snap().dpi_qos} />
        <ValueRow label="Internet Backup" value={snap().internet_backup} />
        <ValueRow label="VPN Client" value={snap().vpn_client} />
      </Values>
    </Sections>
  )
}

function SpeedTest(props: { snapshot: UiSnapshot }) {
  const state = () => speedTestState(props.snapshot)
  const speed = (kbps: number | null) => (kbps === null ? null : speedLabel(kbps))
  return (
    <section class="min-w-0">
      <SectionHeading
        title="Last speed test"
        action={
          <Show when={state() === "done"}>
            <span class="text-caption text-muted-foreground">{formatTimestamp(props.snapshot.speed_when_unix)}</span>
          </Show>
        }
      />
      <div class="py-3">
        <Show
          when={state() === "done"}
          fallback={
            <>
              <p class="text-muted-foreground">{state() === "none" ? "No result" : "Not reported"}</p>
              <Show when={state() === "none"}>
                <p class="text-caption text-muted-foreground">Run a speed test in the TP-Link Deco app.</p>
              </Show>
            </>
          }
        >
          <Figures>
            <Figure label="Download" value={speed(props.snapshot.speed_down)} />
            <Figure label="Upload" value={speed(props.snapshot.speed_up)} />
            <Show when={latencyLabel(props.snapshot.speed_ping)}>
              {(latency) => <Figure label="Latency" value={latency()} />}
            </Show>
            <Show when={props.snapshot.speed_score !== null}>
              <Figure label="Score" value={`${props.snapshot.speed_score} of 60`} />
            </Show>
          </Figures>
          <Show when={props.snapshot.speedtest_label}>
            <p class="mt-2 text-caption text-muted-foreground">Download result: {props.snapshot.speedtest_label}</p>
          </Show>
        </Show>
      </div>
    </section>
  )
}
