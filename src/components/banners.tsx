import { Show } from "solid-js"
import { IconError, IconWarning } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { useDeco } from "~/state"

/**
 * At most one about the connection and one about missing values. Both
 * containers are always there, so that a new banner is read out.
 */
export function Banners() {
  const deco = useDeco()
  const time = () => deco.view().time
  const failure = () => {
    const since = deco.view().hasData ? `Showing data from ${time()}.` : ""
    return [deco.snapshot().error, since].filter(Boolean).join(" ")
  }
  const onConnection = () => deco.place().screen === "connection"
  return (
    <div class="page-x">
      <div role="alert">
        <Show when={deco.view().state === "failed"}>
          <Banner
            danger
            title="Connection failed"
            text={failure()}
            action={onConnection() ? undefined : "Go to Connection"}
            onAction={() => deco.push({ screen: "connection" })}
          />
        </Show>
      </div>
      <div role="status">
        <Show when={deco.view().state === "stale"}>
          <Banner
            title="This data may be out of date"
            text={`Last updated ${time()}.`}
            action="Refresh"
            onAction={deco.refresh}
          />
        </Show>
        <Show when={deco.snapshot().sync_summary}>
          <Banner
            title="Some information could not be read"
            text={deco.snapshot().sync_summary}
            action={onConnection() ? undefined : "View call log"}
            onAction={() => deco.push({ screen: "connection" })}
          />
        </Show>
      </div>
    </div>
  )
}

function Banner(props: { danger?: boolean; title: string; text: string; action?: string; onAction: () => void }) {
  return (
    <div
      class={[
        "mt-3 flex flex-col gap-3 rounded-lg px-4 py-3 pane:flex-row pane:items-center",
        props.danger ? "bg-danger-surface" : "bg-warn-surface",
      ]}
    >
      <div class="flex min-w-0 flex-1 gap-3">
        <span class={["pt-0.5", props.danger ? "text-destructive" : "text-warn"]}>
          <Show when={props.danger} fallback={<IconWarning size={16} />}>
            <IconError size={16} />
          </Show>
        </span>
        <div class="min-w-0">
          <p class="font-semibold">{props.title}</p>
          <p class="text-[0.8125rem]/[1.125rem] wrap-anywhere">{props.text}</p>
        </div>
      </div>
      <Show when={props.action}>
        <Button variant="outline" class="self-start pane:self-center" onClick={() => props.onAction()}>
          {props.action}
        </Button>
      </Show>
    </div>
  )
}
