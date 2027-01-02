import { createSignal, For, Show } from "solid-js"
import type { ChangeAction } from "~/bindings/ChangeAction"
import { ChangeForm, ChangeNotes, type FormField, useChange } from "~/components/change"
import { Button } from "~/components/ui/button"
import type { ListId } from "~/lib/settings-rows"
import { useDeco } from "~/state"

type Values = Record<string, string>
type Form = { title: string; fields: FormField[]; text?: string; action: (values: Values) => ChangeAction }
/** A button of an entry: it opens a form, or sends one change. */
type Action = { label: string; form?: Form; action?: ChangeAction }

const ip = (name: string, label: string, value = ""): FormField => ({ name, label, value, numeric: true })
const PRIVATE = "Only networks behind another device at home, such as 10.20.0.0 with the mask 255.255.255.0."

/** What can be changed in the three lists that the app can change. All others, and old data, give nothing. */
export function createListEdit(id: () => ListId) {
  const deco = useDeco()
  const { settings } = deco
  const snap = deco.snapshot
  const state = () => {
    const now = deco.past() ? null : settings.state()
    switch (id()) {
      case "reservations":
        return now?.reservations ?? null
      case "routes":
        return now?.routes ?? null
      case "blocked":
        return now?.blocked ?? null
      default:
        return null
    }
  }
  const editable = () => {
    const it = state()
    return it !== null && it.refusal === null
  }

  const routeForm = (title: string, route: { name: string; network: string; mask: string; gateway: string }, action: Form["action"]): Form => ({
    title,
    text: PRIVATE,
    fields: [
      { name: "name", label: "Name", value: route.name },
      ip("network", "Network", route.network),
      ip("mask", "Mask", route.mask),
      ip("gateway", "Gateway", route.gateway),
    ],
    action,
  })
  const routeValues = ({ name, network, mask, gateway }: Values) => ({ name, network, mask, gateway })

  const add = (): Form | null => {
    if (!editable()) return null
    if (id() === "reservations") {
      return {
        title: "Reserve an address",
        text: "The device always gets this address from the Deco. Its MAC address stands in its details.",
        fields: [{ name: "mac", label: "MAC address", value: "" }, ip("ip", "IP address")],
        action: ({ mac, ip }) => ({ kind: "reservation_add", mac, ip }),
      }
    }
    if (id() !== "routes") return null
    return routeForm("Add a route", { name: "", network: "", mask: "", gateway: "" }, (values) => ({
      kind: "static_route_add",
      ...routeValues(values),
    }))
  }

  const reservation = (index: number): Action[] => {
    const it = snap().reservations[index]
    if (!it?.mac || !it.ip) return []
    return [
      {
        label: "Change",
        form: {
          title: `Another address for ${it.name || it.mac}`,
          fields: [ip("ip", "IP address", it.ip)],
          action: (values) => ({ kind: "reservation_edit", mac: it.mac, old_ip: it.ip, new_ip: values.ip }),
        },
      },
      { label: "Remove", action: { kind: "reservation_remove", mac: it.mac } },
    ]
  }
  const route = (index: number): Action[] => {
    const shown = snap().static_routes[index]
    const it = settings.state()?.routes?.routes.find((it) => it.network === shown?.network && it.mask === shown.mask)
    if (!it || it.refusal !== null) return []
    const { id, name, network, mask, gateway, enable } = it
    return [
      {
        label: "Change",
        form: routeForm(`Change the route ${name}`, it, (values) => ({
          kind: "static_route_edit",
          id,
          ...routeValues(values),
          enable,
        })),
      },
      {
        label: enable ? "Turn off" : "Turn on",
        action: { kind: "static_route_edit", id, name, network, mask, gateway, enable: !enable },
      },
      { label: "Remove", action: { kind: "static_route_remove", id } },
    ]
  }
  const actions = (index: number): Action[] => {
    if (!editable()) return []
    switch (id()) {
      case "reservations":
        return reservation(index)
      case "routes":
        return route(index)
      case "blocked": {
        const mac = snap().blocked_clients[index]?.mac
        return mac ? [{ label: "Unblock", action: { kind: "client_unblock", mac } }] : []
      }
      default:
        return []
    }
  }
  const send = (action: ChangeAction) => settings.apply(id(), action, state()?.seen ?? "")

  /** The form stays as it was opened when the list changes below it. */
  const [form, setForm] = createSignal<Form | null>(null)
  const open = (next: Form, opener: string) => {
    setForm(next)
    deco.ask(opener)
  }
  const isOpen = () => form() !== null && (deco.question()?.startsWith(`${id()}:`) ?? false)
  return { id, state, add, actions, send, form: () => (isOpen() ? form() : null), open }
}
type ListEdit = ReturnType<typeof createListEdit>

/** Above the entries: the button for a new one, the open form, and how the last change of this list went. */
export function ListEditor(props: { edit: ListEdit; title: string }) {
  const change = useChange(() => props.edit.id())
  const opener = () => `${props.edit.id()}:add`
  return (
    <div class="grid justify-items-start">
      <Show when={props.edit.form() === null && props.edit.add()}>
        {(form) => (
          <Button
            variant="outline"
            class="mt-4"
            data-opener={opener()}
            aria-disabled={change.blocked() ? "true" : undefined}
            onClick={() => !change.blocked() && props.edit.open(form(), opener())}
          >
            {form().title}
          </Button>
        )}
      </Show>
      <Show when={props.edit.form()} keyed>
        {(form) => (
          <ChangeForm
            spot={props.edit.id()}
            title={form.title}
            fields={form.fields}
            text={form.text}
            action="Save"
            onSend={(values) => props.edit.send(form.action(values))}
          />
        )}
      </Show>
      <p role="status" class="muted mt-2 empty:hidden">
        {change.underway() || (change.confirmed() ? "Confirmed by the Deco" : "")}
      </p>
      <div class="mt-2">
        <ChangeNotes
          spot={props.edit.id()}
          label={props.title}
          reason={props.edit.state()?.refusal ?? (props.edit.state() ? change.other() : "")}
        />
      </div>
    </div>
  )
}

export function ListActions(props: { edit: ListEdit; index: number; name: string }) {
  const change = useChange(() => props.edit.id())
  const opener = (label: string) => `${props.edit.id()}:${props.index}:${label}`
  const press = (it: Action) => {
    if (change.blocked()) return
    if (it.form) props.edit.open(it.form, opener(it.label))
    else if (it.action) void props.edit.send(it.action)
  }
  return (
    <span class="flex gap-4">
      <For each={props.edit.actions(props.index)} keyed={(it) => it.label}>
        {(it) => (
          <Button
            variant="text"
            aria-label={`${it().label} ${props.name}`}
            data-opener={opener(it().label)}
            aria-disabled={change.blocked() ? "true" : undefined}
            onClick={() => press(it())}
          >
            {it().label}
          </Button>
        )}
      </For>
    </span>
  )
}
