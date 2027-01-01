import type { JSX } from "@solidjs/web"
import { For, Show } from "solid-js"
import { MainRouter } from "~/old/components/main-router"
import { EmptyLine, Row, SectionHeading, Sections, ValueRow, Values } from "~/old/components/parts"
import { Badge } from "~/old/components/ui/badge"
import { deviceCaption, profileCaption } from "~/lib/information"
import { isAccessPoint } from "~/lib/mode"
import { useDeco } from "~/old/state"

export function Security() {
  const snap = useDeco().snapshot
  const router = () => !isAccessPoint(snap())
  return (
    <Sections>
      <Values title="Protection">
        <Show when={router()}>
          <ValueRow label="HomeShield" value={snap().homeshield} />
        </Show>
        <ValueRow label="Network Quality" value={snap().network_quality} />
      </Values>
      <Show when={router()}>
        <Values title="Family">
          <ValueRow label="Parental controls" value={snap().parental} />
          <ValueRow label="Family Time" value={snap().family_time} />
          <ValueRow label="Family Care" value={snap().family_care} />
        </Values>
        <Named
          title="Parental profiles"
          items={snap().parental_profiles}
          reported={snap().parental_reported}
          empty="No parental control profiles"
          nameless="Unnamed profile"
          caption={profileCaption}
        >
          {(profile) => (profile().internet_blocked ? "Paused" : "Active")}
        </Named>
      </Show>
      <Values title="Access control">
        <ValueRow label="Access Control" value={snap().access_control} />
      </Values>
      <Named
        title="Access control list"
        items={snap().access_control_list}
        reported={snap().access_control_list_reported}
        empty="No access control entries"
        nameless="Unknown device"
        caption={deviceCaption}
      >
        {() => <Badge>Listed</Badge>}
      </Named>
      <Named
        title="Blocked clients"
        items={snap().blocked_clients}
        reported={snap().blocked_clients_reported}
        empty="No blocked clients"
        nameless="Unknown device"
        caption={deviceCaption}
      >
        {() => <Badge variant="danger">Blocked</Badge>}
      </Named>
      <MainRouter does="HomeShield and parental controls" />
    </Sections>
  )
}

/** A counted list of named things, each with its state at the right. */
function Named<T extends { name: string }>(props: {
  title: string
  items: T[]
  reported: boolean
  empty: string
  nameless: string
  caption: (item: T) => string
  children: (item: () => T) => JSX.Element
}) {
  return (
    <section class="min-w-0">
      <SectionHeading title={props.title} count={props.reported ? props.items.length : undefined} />
      <Show
        when={props.reported && props.items.length > 0}
        fallback={<EmptyLine text={props.reported ? props.empty : "Not reported"} />}
      >
        <dl>
          <For each={props.items} keyed={false}>
            {(item) => (
              <Row named label={item().name.trim() || props.nameless} caption={props.caption(item())}>
                {props.children(item)}
              </Row>
            )}
          </For>
        </dl>
      </Show>
    </section>
  )
}
