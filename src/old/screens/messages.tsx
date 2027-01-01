import { For, Match, Show, Switch } from "solid-js"
import type { UiMessage } from "~/bindings/UiMessage"
import { EmptyState } from "~/old/components/parts"
import { Badge } from "~/old/components/ui/badge"
import { formatTimestamp } from "~/lib/format"
import { messageTitle } from "~/lib/information"
import { useDeco } from "~/old/state"

export function Messages() {
  const snap = useDeco().snapshot
  const count = () => snap().message_count
  return (
    <div class="max-w-[44rem]">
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
          <EmptyState
            title="Not reported"
            text="Deco does not ask for messages, because reading them might mark them as read."
          />
        </Match>
        <Match when={snap().messages.length === 0 && count() > 0}>
          <EmptyState
            title={count() === 1 ? "1 message" : `${count()} messages`}
            text="The Deco reported a count but no text."
          />
        </Match>
        <Match when={snap().messages.length === 0}>
          <EmptyState title="No messages" text="Messages from your Deco appear here." />
        </Match>
      </Switch>
      <p class="mt-6 max-w-prose text-caption text-muted-foreground">
        Read-only. Approving requests stays in the Deco mobile app. Its reward-time choices are 0.5 h, 1 h, 2 h, and
        Unlimited, with 30 minutes preselected.
      </p>
    </div>
  )
}

function Message(props: { message: UiMessage }) {
  return (
    <li class="border-b border-border py-3 last:border-b-0">
      <div class="flex items-start justify-between gap-6">
        <p class="flex min-w-0 flex-wrap items-start gap-x-2 gap-y-1">
          <bdi class={["min-w-0 text-left wrap-anywhere", props.message.read ? "font-medium" : "font-semibold"]}>
            {messageTitle(props.message)}
          </bdi>
          <Show when={!props.message.read}>
            <Badge variant="brand">Unread</Badge>
          </Show>
        </p>
        <span class="shrink-0 text-caption/5.5 text-muted-foreground">{formatTimestamp(props.message.time_unix)}</span>
      </div>
      <Show when={props.message.detail.trim()}>
        {(detail) => (
          <p class="mt-1 max-w-prose text-muted-foreground">
            <bdi class="block text-left wrap-anywhere">{detail()}</bdi>
          </p>
        )}
      </Show>
    </li>
  )
}
