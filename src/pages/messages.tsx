import { For, Match, Show, Switch } from "solid-js"
import type { UiMessage } from "~/bindings/UiMessage"
import { formatTimestamp } from "~/lib/format"
import { messageTitle } from "~/lib/information"
import { useDeco } from "~/state"

export function Messages() {
  const snap = useDeco().snapshot
  return (
    <div class="page max-w-190">
      <h1 tabindex="-1" class="mb-4">
        Messages
      </h1>
      <Switch
        fallback={
          <ul>
            <For each={snap().messages} keyed={false}>
              {(message) => <Message message={message()} />}
            </For>
          </ul>
        }
      >
        <Match when={!snap().messages_reported}>
          <Empty
            title="Not reported"
            text="Deco does not ask for messages, because reading them might mark them as read."
          />
        </Match>
        <Match when={snap().messages.length === 0 && snap().message_count > 0}>
          <Empty
            title={`${snap().message_count} ${snap().message_count === 1 ? "message" : "messages"}`}
            text="The Deco reported a count but no text."
          />
        </Match>
        <Match when={snap().messages.length === 0}>
          <Empty title="No messages" />
        </Match>
      </Switch>
      <p class="muted mt-5 max-w-prose text-caption">Read-only. Approving requests stays in the Deco mobile app.</p>
    </div>
  )
}

const Empty = (props: { title: string; text?: string }) => (
  <div class="max-w-prose border-t border-border py-4">
    <p class="font-medium">{props.title}</p>
    <Show when={props.text}>
      <p class="muted">{props.text}</p>
    </Show>
  </div>
)

function Message(props: { message: UiMessage }) {
  const when = () =>
    [!props.message.read && "New", formatTimestamp(props.message.time_unix)].filter(Boolean).join(", ")
  return (
    <li class="row flex-nowrap">
      <div class="min-w-0">
        <p dir="auto" class={["text-left wrap-anywhere", props.message.read ? "font-medium" : "font-semibold"]}>
          {messageTitle(props.message)}
        </p>
        <Show when={props.message.detail.trim()}>
          {(detail) => (
            <p dir="auto" class="muted text-left text-caption wrap-anywhere">
              {detail()}
            </p>
          )}
        </Show>
      </div>
      <Show when={when()}>
        <span class="value shrink-0">{when()}</span>
      </Show>
    </li>
  )
}
