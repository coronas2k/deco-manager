import type { JSX } from "@solidjs/web"
import { createSignal, onSettled, Show } from "solid-js"
import { Button } from "~/components/ui/button"
import { Skeleton } from "~/components/ui/skeleton"
import type { Tone } from "~/lib/connection"
import { rateLabel } from "~/lib/format"
import { placeLabel } from "~/lib/nav"
import { cn } from "~/lib/utils"
import { useDeco } from "~/state"

const TONES: Record<Tone, string> = {
  ok: "bg-ok",
  warn: "bg-warn",
  destructive: "bg-destructive",
  idle: "bg-idle",
}

/** Always stands next to a word that says the same. */
export function StatusDot(props: { tone: Tone; class?: string }) {
  return <span aria-hidden="true" class={cn("status-dot block size-2", TONES[props.tone], props.class)} />
}

/** Text that came from the router. Its own direction decides how it reads, not where it stands. */
export function RouterText(props: { text: string; class?: string }) {
  return (
    <bdi dir="auto" title={props.text} class={cn("block truncate text-left", props.class)}>
      {props.text}
    </bdi>
  )
}

export function SectionHeading(props: { title: string; count?: number; action?: JSX.Element }) {
  return (
    <div class="mb-1 flex items-center justify-between gap-6">
      <h2 class="text-[0.8125rem]/5 font-semibold">
        {props.title}
        <Show when={props.count !== undefined}>
          <span class="ml-2 font-normal text-muted-foreground">{props.count}</span>
        </Show>
      </h2>
      {props.action}
    </div>
  )
}

/** A read-only line. Goes inside a `<dl>`. */
export function ValueRow(props: { label: string; value: string; caption?: string }) {
  return (
    <div class="flex min-h-11 justify-between gap-6 border-b border-border py-3 last:border-b-0 pointer-coarse:min-h-13">
      <dt class="max-w-[45%] shrink-0 font-medium">
        {props.label}
        <Show when={props.caption}>
          <span class="block text-xs font-normal text-muted-foreground">{props.caption}</span>
        </Show>
      </dt>
      <dd class="min-w-0 text-right wrap-anywhere text-muted-foreground">
        <bdi>{props.value || "Not reported"}</bdi>
      </dd>
    </div>
  )
}

/** A rate that nobody reported. A screen reader would spell out the dashes. */
export function NoRate() {
  return (
    <>
      <span aria-hidden="true">- -</span>
      <span class="sr-only">No rate</span>
    </>
  )
}

/** One large rate. Goes inside a `<dl>`. */
export function Metric(props: { label: string; kbps: number }) {
  const parts = () => rateLabel(props.kbps).split(" ")
  return (
    <div class="min-w-36">
      <dt class="text-[0.8125rem]/[1.125rem] text-muted-foreground">{props.label}</dt>
      <dd class="text-[2.25rem]/10 wide:text-[2.75rem]/12">
        <Show when={props.kbps >= 0} fallback={<NoRate />}>
          {parts()[0]} <span class="text-base">{parts()[1]}</span>
        </Show>
      </dd>
    </div>
  )
}

export function EmptyState(props: { title: string; text: string; action?: string; onAction?: () => void }) {
  return (
    <div class="pt-6">
      <p class="font-medium">{props.title}</p>
      <p class="mt-1 text-[0.8125rem]/[1.125rem] text-muted-foreground">{props.text}</p>
      <Show when={props.action}>
        <Button variant="outline" class="mt-4" onClick={() => props.onAction?.()}>
          {props.action}
        </Button>
      </Show>
    </div>
  )
}

export function NotBuiltYet() {
  const deco = useDeco()
  return <EmptyState title={placeLabel(deco.place())} text="This screen is not built yet." />
}

/** Stands in for a screen without data. A short wait shows nothing at all. */
export function LoadingRows() {
  const [late, setLate] = createSignal(false)
  onSettled(() => {
    const timer = setTimeout(() => setLate(true), 200)
    return () => clearTimeout(timer)
  })
  return (
    <div aria-busy="true">
      <span class="sr-only">Loading</span>
      <Show when={late()}>
        <LoadingRow />
        <LoadingRow />
        <LoadingRow />
        <LoadingRow />
        <LoadingRow />
      </Show>
    </div>
  )
}

function LoadingRow() {
  return (
    <div class="flex min-h-11 items-center justify-between border-b border-border last:border-b-0">
      <Skeleton class="h-4 w-24" />
      <Skeleton class="h-4 w-36" />
    </div>
  )
}
