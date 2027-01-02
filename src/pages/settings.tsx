import { createEffect, createMemo, For, Show } from "solid-js"
import { ChangeNotes, openChange } from "~/components/change"
import { Log } from "~/components/log"
import { IconChevronRight } from "~/components/icons"
import { ValueRow } from "~/components/parts"
import { SectionList } from "~/components/section-list"
import { SettingRow } from "~/components/setting-row"
import { RadioGroup, RadioGroupItem } from "~/components/ui/radio-group"
import { spotLabel, spotOf } from "~/lib/changes"
import type { ConnectionState } from "~/lib/connection"
import { type Section, type SectionId, settingSections } from "~/lib/settings-rows"
import { useDeco } from "~/state"
import { version } from "../../package.json"

const LOOKS = [
  ["system", "System"],
  ["light", "Light"],
  ["dark", "Dark"],
] as const

/** What has to happen before a setting can be changed again. */
const LOCKED: Partial<Record<ConnectionState, string>> = {
  paused: "Resume to change a setting.",
  stale: "Refresh to change a setting.",
}

/** Where the changes of a row with more than a switch tell how they went. */
const ROW_SPOTS = { guest: "guest_power", mlo: "mlo", eco: "eco_mode", qos: "qos_rates" } as const

export function Settings() {
  const deco = useDeco()
  const sections = createMemo(() => settingSections(deco.snapshot(), openChange(deco.settings)?.setting ?? undefined))
  /** A change that has no row here, such as the one of a device that is gone. It can be cleared here too. */
  const elsewhere = () => {
    const it = openChange(deco.settings)
    if (!it || it.setting !== null || it.stage === "refused") return null
    return hasRow(spotOf(it)) ? null : spotOf(it)
  }
  const hasRow = (spot: string) => {
    const guest = deco.past() ? null : deco.settings.state()?.guest
    if (spot === "guest_time") return guest?.time != null
    if (spot === "guest_isolation") return guest?.isolated != null
    if (spot === "guest_limit") return guest?.limit != null
    const rows = sections().flatMap((it) => it.rows)
    return rows.some((it) => it.control !== undefined && ROW_SPOTS[it.control] === spot)
  }
  const all = (): { id: SectionId; title: string }[] => [
    ...sections(),
    { id: "this-app", title: "This app" },
    { id: "log", title: "Log" },
  ]
  // With the switches goes the question of one. Otherwise Back would first close what nobody sees.
  createEffect(deco.past, (past) => {
    if (past && deco.question()) deco.cancelQuestion()
  })
  return (
    <div class="page settings">
      <header>
        <h1 tabindex="-1">Settings</h1>
        <Show when={deco.past()}>
          <p class="muted mt-1">{LOCKED[deco.view().state] ?? "Settings can be changed again when Deco is connected."}</p>
        </Show>
        <Show when={elsewhere() !== null}>
          <div class="mt-4 grid gap-3 border-y border-border py-4">
            <b class="font-semibold">{spotLabel(elsewhere() ?? "")}</b>
            <ChangeNotes spot={elsewhere() ?? ""} label={spotLabel(elsewhere() ?? "")} />
          </div>
        </Show>
      </header>
      <SectionList sections={all()} />
      <div class="sections">
        <For each={sections()} keyed={(it) => it.id}>
          {(it) => <ValueSection section={it()} />}
        </For>
        <section id="this-app">
          <h2 tabindex="-1">This app</h2>
          <div class="row flex-wrap gap-2">
            <span id="appearance">Appearance</span>
            <RadioGroup
              aria-labelledby="appearance"
              value={deco.appearance()}
              onValueChange={(look) => deco.setAppearance(String(look ?? "system"))}
            >
              <For each={LOOKS}>{([value, label]) => <RadioGroupItem value={value}>{label}</RadioGroupItem>}</For>
            </RadioGroup>
          </div>
          <button type="button" class="row" data-opener="about" onClick={() => deco.openSub({ kind: "about" }, "about")}>
            <span>About Deco</span>
            <span class="value">
              Version {version}
              <IconChevronRight size={16} />
            </span>
          </button>
        </section>
        <section id="log" class="log-area">
          <h2 tabindex="-1">Log</h2>
          <Log />
        </section>
      </div>
    </div>
  )
}

function ValueSection(props: { section: Section }) {
  return (
    <section id={props.section.id}>
      <h2 tabindex="-1">{props.section.title}</h2>
      <Show
        when={props.section.text}
        fallback={
          <For each={props.section.rows} keyed={(row) => row.id}>
            {(row) => <SettingRow row={row()} />}
          </For>
        }
      >
        {(text) => (
          <>
            <p class="muted pb-2.5">{text()}</p>
            <dl>
              <For each={props.section.rows} keyed={(row) => row.id}>
                {(row) => (
                  <ValueRow id={row().id} label={row().label}>
                    {row().value}
                  </ValueRow>
                )}
              </For>
            </dl>
          </>
        )}
      </Show>
    </section>
  )
}
